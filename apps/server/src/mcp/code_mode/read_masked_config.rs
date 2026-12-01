use serde_json::Value;
use std::path::Path;
use usemcpkit_auth::config::{load_config, redact_config};

/// The saved config with its secrets and tokens masked, as `usemcpkit config` prints it.
pub async fn read_masked_config(home: &Path) -> Result<Value, String> {
    let config = load_config(home).await.map_err(|error| error.0)?;
    Ok(Value::Object(redact_config(&config)))
}
