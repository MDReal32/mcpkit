mod support;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;
use support::{FolderFetcher, call_context, run_code};
use tempfile::TempDir;
use usemcpkit_core::LocalFuture;
use usemcpkit_http::{HttpClient, HttpError, HttpRequest, HttpResponse};
use usemcpkit_manifest::registry::RegistryServer;
use usemcpkit_registry::RegistryContext;
use usemcpkit_servers::catalog::RegistryCatalog;
use usemcpkit_servers::mcp::{EXECUTE_TOOL, McpServer, SEARCH_TOOL};

const REGISTRY_URL: &str = "https://registry.test";

const SECRET: &str = "super-secret-token";

/// An HTTP client that fails any request, since none of these runs may reach the network.
struct OfflineClient;

impl HttpClient for OfflineClient {
    fn send<'a>(
        &'a self,
        request: &'a HttpRequest,
        _timeout: Duration,
    ) -> LocalFuture<'a, Result<HttpResponse, HttpError>> {
        let error = HttpError(format!("unexpected request to {}", request.url));
        Box::pin(async move { Err(error) })
    }
}

fn write_registry(root: &Path) -> Vec<RegistryServer> {
    let manifest = json!({
        "name": "tracker",
        "category": "test",
        "version": "1.0.0",
        "baseUrl": "https://tracker.test",
        "tools": [],
    })
    .to_string();
    let server = RegistryServer {
        id: "test:tracker".into(),
        version: "1.0.0".into(),
        url: "test/tracker.json".into(),
        sha256: format!("{:x}", Sha256::digest(manifest.as_bytes())),
        description: None,
        upstream: false,
        openapi: false,
        disabled: false,
    };
    std::fs::create_dir_all(root.join("test")).unwrap();
    std::fs::write(root.join("test/tracker.json"), &manifest).unwrap();
    std::fs::write(
        root.join("index.json"),
        serde_json::to_string(&json!({ "servers": [&server] })).unwrap(),
    )
    .unwrap();
    vec![server]
}

fn maintenance_server(workspace: &TempDir) -> McpServer<FolderFetcher> {
    let registry = workspace.path().join("registry");
    let home = workspace.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let servers = write_registry(&registry);
    let context = RegistryContext::new(
        workspace.path().join("manifests"),
        REGISTRY_URL.into(),
        FolderFetcher::new(registry, REGISTRY_URL),
    );
    let home_text = home.to_string_lossy().into_owned();
    let calls = call_context(&home, &[("USEMCPKIT_HOME", home_text.as_str())], Rc::new(OfflineClient));
    McpServer::new(RegistryCatalog::new(servers, context, calls.clone()), calls)
}

fn result_of(run: &Value) -> &Value {
    assert_ne!(run["isError"], json!(true), "{run}");
    &run["structuredContent"]["result"]
}

#[tokio::test]
async fn update_refreshes_the_cached_registry_like_the_update_command() {
    let workspace = TempDir::new().unwrap();
    let server = maintenance_server(&workspace);

    let run = run_code(&server, EXECUTE_TOOL, "async () => codemode.update()").await;

    assert_eq!(result_of(&run), &json!({ "servers": 1, "refreshed": [], "failed": [] }));
    assert!(workspace.path().join("manifests/index.json").is_file());
}

#[tokio::test]
async fn upgrade_updates_the_manifests_and_reports_a_binary_that_is_not_installed() {
    let workspace = TempDir::new().unwrap();
    let server = maintenance_server(&workspace);

    let run = run_code(&server, EXECUTE_TOOL, "async () => codemode.upgrade()").await;

    let result = result_of(&run);
    assert_eq!(result["manifests"]["servers"], json!(1));
    assert_eq!(result["binary"]["status"], json!("not-installed"));
    assert!(result["binary"]["path"].as_str().unwrap().contains("bin"));
}

#[tokio::test]
async fn config_masks_every_saved_secret() {
    let workspace = TempDir::new().unwrap();
    let server = maintenance_server(&workspace);
    let config = json!({
        "version": 1,
        "servers": { "test": { "tracker": { "hosts": { "tracker.test": { "secrets": { "TRACKER_TOKEN": SECRET } } } } } },
    });
    std::fs::write(workspace.path().join("home/config.json"), config.to_string()).unwrap();

    let run = run_code(&server, EXECUTE_TOOL, "async () => codemode.config()").await;

    let text = run.to_string();
    assert!(!text.contains(SECRET), "{text}");
    let masked = &result_of(&run)["servers"]["test"]["tracker"]["hosts"]["tracker.test"]["secrets"];
    assert_eq!(masked["TRACKER_TOKEN"], json!("********"));
}

#[tokio::test]
async fn search_cannot_update_upgrade_or_read_the_config() {
    let workspace = TempDir::new().unwrap();
    let server = maintenance_server(&workspace);

    for function in ["update", "upgrade", "config"] {
        let code = format!("async () => codemode.{function}()");
        let refused = run_code(&server, SEARCH_TOOL, &code).await;

        assert_eq!(refused["isError"], json!(true), "{function}: {refused}");
        let text = refused["content"][0]["text"].as_str().unwrap();
        assert!(
            text.contains(&format!("codemode.{function} is only available in the execute tool")),
            "{function}: {text}"
        );
    }
}
