use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ProbeResult {
    pub name: String,
    pub url: String,
    pub expected_status: u16,
    pub status: Option<u16>,
    pub latency_ms: u64,
    pub ok: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct LatencySummary {
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
    pub min_ms: Option<u64>,
    pub avg_ms: Option<f64>,
    pub p95_ms: Option<u64>,
    pub max_ms: Option<u64>,
}

pub fn summarize_results(results: &[ProbeResult]) -> LatencySummary {
    let total = results.len();
    let passed = results.iter().filter(|r| r.ok).count();
    let failed = total.saturating_sub(passed);

    let mut latencies: Vec<u64> = results.iter().map(|r| r.latency_ms).collect();
    latencies.sort_unstable();

    if latencies.is_empty() {
        return LatencySummary {
            total: 0,
            passed: 0,
            failed: 0,
            min_ms: None,
            avg_ms: None,
            p95_ms: None,
            max_ms: None,
        };
    }

    let sum: u64 = latencies.iter().sum();
    let avg = ((sum as f64 / latencies.len() as f64) * 100.0).round() / 100.0;
    let p95_idx = (((latencies.len() as f64) * 0.95).ceil() as usize)
        .saturating_sub(1)
        .min(latencies.len() - 1);

    LatencySummary {
        total,
        passed,
        failed,
        min_ms: latencies.first().copied(),
        avg_ms: Some(avg),
        p95_ms: Some(latencies[p95_idx]),
        max_ms: latencies.last().copied(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(ms: u64, ok: bool) -> ProbeResult {
        ProbeResult {
            name: "t".into(),
            url: "https://example.com".into(),
            expected_status: 200,
            status: if ok { Some(200) } else { Some(500) },
            latency_ms: ms,
            ok,
            error: None,
        }
    }

    #[test]
    fn summarizes_pass_fail_and_percentiles() {
        let rows = vec![sample(20, true), sample(40, true), sample(120, false)];
        let s = summarize_results(&rows);
        assert_eq!(s.total, 3);
        assert_eq!(s.passed, 2);
        assert_eq!(s.failed, 1);
        assert_eq!(s.min_ms, Some(20));
        assert_eq!(s.max_ms, Some(120));
        assert_eq!(s.avg_ms, Some(60.0));
        assert_eq!(s.p95_ms, Some(120));
    }
}
