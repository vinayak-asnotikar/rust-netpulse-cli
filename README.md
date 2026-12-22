# rust-netpulse-cli

A fast, lightweight concurrent HTTP health and latency checker CLI written in **Rust** (`tokio` + `reqwest` with `rustls-tls`, zero OpenSSL system dependency).

Point it at a JSON target manifest or pass URLs directly from the command line to check endpoint availability, HTTP status codes, and response latency (`min`, `avg`, `p95`, `max`) in Markdown or JSON format.

## Features
- **Concurrent Probing:** Checks multiple endpoints concurrently using `tokio` tasks with configurable timeout (`--timeout-ms`).
- **Flexible Input:** Accepts direct CLI URLs or a structured JSON manifest (`--file examples/targets.json`) with per-endpoint expected status codes.
- **Zero OpenSSL Pain:** Uses `rustls-tls` so it compiles cleanly on Windows, macOS, Linux, and slim Docker containers.
- **CI & Incident Friendly:** Emits readable Markdown tables (`--format markdown`) or JSON (`--format json`) and returns exit code `1` when `--strict` is set and any probe fails.

## Quick Start
```bash
# Run unit tests
cargo test

# Probe direct URLs
cargo run -- https://example.com https://cloudflare.com

# Probe from a JSON manifest with Markdown or JSON output
cargo run -- --file examples/targets.json --format markdown
cargo run -- --file examples/targets.json --format json --timeout-ms 4000 --strict
```

## Manifest Format (`examples/targets.json`)
```json
[
  { "name": "Example Home", "url": "https://example.com", "expected_status": 200 },
  { "name": "HTTPBin OK", "url": "https://httpbin.org/status/200", "expected_status": 200 }
]
```

## License
MIT
