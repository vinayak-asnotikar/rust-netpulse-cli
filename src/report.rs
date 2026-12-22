use crate::stats::{LatencySummary, ProbeResult};
use serde::Serialize;

#[derive(Serialize)]
struct JsonReport<'a> {
    summary: &'a LatencySummary,
    results: &'a [ProbeResult],
}

pub fn render_json(summary: &LatencySummary, results: &[ProbeResult]) -> String {
    let payload = JsonReport { summary, results };
    serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".to_string())
}

pub fn render_markdown(summary: &LatencySummary, results: &[ProbeResult]) -> String {
    let mut out = String::new();
    out.push_str("# NetPulse Health Report

");
    out.push_str(&format!(
        "- **Checks:** {} total | {} passed | {} failed
",
        summary.total, summary.passed, summary.failed
    ));
    if let (Some(min_ms), Some(avg_ms), Some(p95_ms), Some(max_ms)) = (
        summary.min_ms,
        summary.avg_ms,
        summary.p95_ms,
        summary.max_ms,
    ) {
        out.push_str(&format!(
            "- **Latency (ms):** min={min_ms} | avg={avg_ms:.2} | p95={p95_ms} | max={max_ms}
"
        ));
    }
    out.push_str("
| Target | Status | Latency | Result |
");
    out.push_str("| :--- | :---: | ---: | :---: |
");

    for r in results {
        let status_str = r
            .status
            .map(|c| c.to_string())
            .unwrap_or_else(|| "ERR".to_string());
        let badge = if r.ok {
            "PASS".to_string()
        } else if let Some(ref err) = r.error {
            format!("FAIL ({err})")
        } else {
            format!("FAIL (expected {})", r.expected_status)
        };
        out.push_str(&format!(
            "| `{}` | {} | {} ms | {} |
",
            r.name, status_str, r.latency_ms, badge
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stats::summarize_results;

    #[test]
    fn renders_markdown_table() {
        let rows = vec![ProbeResult {
            name: "API".into(),
            url: "https://example.com".into(),
            expected_status: 200,
            status: Some(200),
            latency_ms: 42,
            ok: true,
            error: None,
        }];
        let summary = summarize_results(&rows);
        let md = render_markdown(&summary, &rows);
        assert!(md.contains("NetPulse Health Report"));
        assert!(md.contains("| `API` | 200 | 42 ms | PASS |"));
    }
}
