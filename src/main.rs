use netpulse_cli::config::{parse_cli_args, OutputFormat, ProbeTarget};
use netpulse_cli::report::{render_json, render_markdown};
use netpulse_cli::stats::{summarize_results, ProbeResult};
use std::process::ExitCode;
use std::time::{Duration, Instant};
use tokio::task::JoinSet;

async fn probe_one(client: reqwest::Client, target: ProbeTarget) -> ProbeResult {
    let start = Instant::now();
    match client.get(&target.url).send().await {
        Ok(resp) => {
            let latency_ms = start.elapsed().as_millis() as u64;
            let code = resp.status().as_u16();
            let ok = code == target.expected_status;
            ProbeResult {
                name: target.name,
                url: target.url,
                expected_status: target.expected_status,
                status: Some(code),
                latency_ms,
                ok,
                error: None,
            }
        }
        Err(err) => {
            let latency_ms = start.elapsed().as_millis() as u64;
            let kind = if err.is_timeout() {
                "timeout"
            } else if err.is_connect() {
                "connection error"
            } else {
                "request error"
            };
            ProbeResult {
                name: target.name,
                url: target.url,
                expected_status: target.expected_status,
                status: None,
                latency_ms,
                ok: false,
                error: Some(kind.to_string()),
            }
        }
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!(
            "Usage: netpulse-cli [--file targets.json] [--timeout-ms 5000] [--format markdown|json] [--strict] [URL ...]"
        );
        return ExitCode::SUCCESS;
    }

    let opts = match parse_cli_args(&args) {
        Ok(o) => o,
        Err(msg) => {
            eprintln!("Error: {msg}");
            return ExitCode::from(2);
        }
    };

    let client = match reqwest::Client::builder()
        .timeout(Duration::from_millis(opts.timeout_ms))
        .user_agent("netpulse-cli/0.1.0")
        .build()
    {
        Ok(c) => c,
        Err(err) => {
            eprintln!("Failed to build HTTP client: {err}");
            return ExitCode::from(2);
        }
    };

    let mut set = JoinSet::new();
    for (idx, target) in opts.targets.into_iter().enumerate() {
        let c = client.clone();
        set.spawn(async move { (idx, probe_one(c, target).await) });
    }

    let mut indexed: Vec<(usize, ProbeResult)> = Vec::new();
    while let Some(res) = set.join_next().await {
        if let Ok(item) = res {
            indexed.push(item);
        }
    }
    indexed.sort_by_key(|(idx, _)| *idx);
    let results: Vec<ProbeResult> = indexed.into_iter().map(|(_, r)| r).collect();
    let summary = summarize_results(&results);

    match opts.format {
        OutputFormat::Markdown => print!("{}", render_markdown(&summary, &results)),
        OutputFormat::Json => println!("{}", render_json(&summary, &results)),
    }

    if opts.strict && summary.failed > 0 {
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}
