use serde_json::{Value, json};
use usemcpkit_registry::SyncReport;

/// What `codemode.update()` resolves to: how many servers the registry lists, which cached files were refreshed and
/// which could not be.
pub fn sync_report_json(report: &SyncReport) -> Value {
    let failed: Vec<Value> = report
        .failed
        .iter()
        .map(|failure| json!({ "id": failure.id, "error": failure.error }))
        .collect();
    json!({
        "servers": report.servers,
        "refreshed": report.refreshed,
        "failed": failed,
    })
}
