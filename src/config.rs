use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProbeTarget {
    pub name: String,
    pub url: String,
    #[serde(default = "default_expected_status")]
    pub expected_status: u16,
}

fn default_expected_status() -> u16 {
    200
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutputFormat {
    Markdown,
    Json,
}

#[derive(Debug, Clone)]
pub struct CliOptions {
    pub targets: Vec<ProbeTarget>,
    pub timeout_ms: u64,
    pub format: OutputFormat,
    pub strict: bool,
}

pub fn load_targets_from_file(path: &Path) -> Result<Vec<ProbeTarget>, String> {
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("Unable to read targets file '{}': {e}", path.display()))?;
    parse_targets_json(&raw)
}

pub fn parse_targets_json(raw: &str) -> Result<Vec<ProbeTarget>, String> {
    let targets: Vec<ProbeTarget> =
        serde_json::from_str(raw).map_err(|e| format!("Invalid targets JSON: {e}"))?;
    if targets.is_empty() {
        return Err("Targets file contains an empty list".to_string());
    }
    for t in &targets {
        if !t.url.starts_with("http://") && !t.url.starts_with("https://") {
            return Err(format!("Invalid URL scheme for '{}': {}", t.name, t.url));
        }
    }
    Ok(targets)
}

pub fn parse_cli_args(args: &[String]) -> Result<CliOptions, String> {
    let mut file_path: Option<String> = None;
    let mut direct_urls: Vec<String> = Vec::new();
    let mut timeout_ms: u64 = 5000;
    let mut format = OutputFormat::Markdown;
    let mut strict = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--file" | "-f" => {
                i += 1;
                let val = args
                    .get(i)
                    .ok_or_else(|| "Missing path after --file".to_string())?;
                file_path = Some(val.clone());
            }
            "--timeout-ms" | "-t" => {
                i += 1;
                let val = args
                    .get(i)
                    .ok_or_else(|| "Missing number after --timeout-ms".to_string())?;
                timeout_ms = val
                    .parse::<u64>()
                    .map_err(|_| format!("Invalid --timeout-ms value: {val}"))?;
            }
            "--format" => {
                i += 1;
                let val = args
                    .get(i)
                    .ok_or_else(|| "Missing value after --format".to_string())?;
                format = match val.to_lowercase().as_str() {
                    "markdown" | "md" => OutputFormat::Markdown,
                    "json" => OutputFormat::Json,
                    other => return Err(format!("Unsupported format '{other}'. Use markdown or json.")),
                };
            }
            "--strict" => {
                strict = true;
            }
            arg if arg.starts_with('-') => {
                return Err(format!("Unknown flag: {arg}"));
            }
            url => {
                direct_urls.push(url.to_string());
            }
        }
        i += 1;
    }

    let mut targets = Vec::new();
    if let Some(fp) = file_path {
        targets.extend(load_targets_from_file(Path::new(&fp))?);
    }
    for url in direct_urls {
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return Err(format!("URL must start with http:// or https://: {url}"));
        }
        targets.push(ProbeTarget {
            name: url.clone(),
            url,
            expected_status: 200,
        });
    }

    if targets.is_empty() {
        return Err(
            "No targets provided. Pass URLs or --file <targets.json>.".to_string(),
        );
    }

    Ok(CliOptions {
        targets,
        timeout_ms,
        format,
        strict,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_targets_json() {
        let raw = r#"[{"name":"Home","url":"https://example.com"}]"#;
        let parsed = parse_targets_json(raw).expect("should parse");
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].expected_status, 200);
    }

    #[test]
    fn rejects_invalid_url_scheme() {
        let raw = r#"[{"name":"Bad","url":"ftp://example.com"}]"#;
        assert!(parse_targets_json(raw).is_err());
    }

    #[test]
    fn parses_cli_flags_and_urls() {
        let args: Vec<String> = vec![
            "--timeout-ms",
            "2500",
            "--format",
            "json",
            "--strict",
            "https://example.com",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        let opts = parse_cli_args(&args).expect("cli parse ok");
        assert_eq!(opts.timeout_ms, 2500);
        assert_eq!(opts.format, OutputFormat::Json);
        assert!(opts.strict);
        assert_eq!(opts.targets.len(), 1);
    }
}
