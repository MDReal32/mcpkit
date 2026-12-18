use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use super::credential_file::CredentialFile;
use super::write_private::write_private;
use crate::{AuthError, SelfHostedSite, StoredClient, StoredHost, StoredToken};

/// The one file that keeps registered clients and tokens, readable only by its owner.
#[derive(Debug, Clone)]
pub struct CredentialStore {
    path: PathBuf,
}

impl CredentialStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// The saved token of a server.
    pub fn token(&self, server: &str) -> Result<Option<StoredToken>, AuthError> {
        Ok(self.read()?.servers.get(server).cloned())
    }

    /// The client registered with an issuer.
    pub fn client(&self, issuer: &str) -> Result<Option<StoredClient>, AuthError> {
        Ok(self.read()?.clients.get(issuer).cloned())
    }

    pub fn save_token(&self, server: &str, token: StoredToken) -> Result<(), AuthError> {
        let mut file = self.read()?;
        file.servers.insert(String::from(server), token);
        self.write(&file)
    }

    pub fn save_client(&self, issuer: &str, client: StoredClient) -> Result<(), AuthError> {
        let mut file = self.read()?;
        file.clients.insert(String::from(issuer), client);
        self.write(&file)
    }

    /// The self-hosted sites the user added to a server, by name.
    pub fn self_hosted(&self, server: &str) -> Result<BTreeMap<String, SelfHostedSite>, AuthError> {
        Ok(self.read()?.self_hosted.remove(server).unwrap_or_default())
    }

    /// Saves a self-hosted site, in place of the one with the same name.
    pub fn save_self_hosted(&self, server: &str, name: &str, site: SelfHostedSite) -> Result<(), AuthError> {
        let mut file = self.read()?;
        file.self_hosted
            .entry(String::from(server))
            .or_default()
            .insert(String::from(name), site);
        self.write(&file)
    }

    /// Saves one product of a self-hosted site, such as a replaced token. The site must exist.
    pub fn save_self_hosted_product(
        &self,
        server: &str,
        name: &str,
        product: &str,
        host: StoredHost,
    ) -> Result<(), AuthError> {
        let mut file = self.read()?;
        let site = file
            .self_hosted
            .get_mut(server)
            .and_then(|sites| sites.get_mut(name))
            .ok_or_else(|| AuthError::Invalid(format!("{server} has no self-hosted site {name}")))?;
        site.insert(String::from(product), host);
        self.write(&file)
    }

    /// Removes a self-hosted site and its tokens. Returns whether it existed.
    pub fn remove_self_hosted(&self, server: &str, name: &str) -> Result<bool, AuthError> {
        let mut file = self.read()?;
        let Some(sites) = file.self_hosted.get_mut(server) else {
            return Ok(false);
        };
        if sites.remove(name).is_none() {
            return Ok(false);
        }
        if sites.is_empty() {
            file.self_hosted.remove(server);
        }
        self.write(&file)?;
        Ok(true)
    }

    fn read(&self) -> Result<CredentialFile, AuthError> {
        match fs::read_to_string(&self.path) {
            Ok(text) => toml::from_str(&text).map_err(AuthError::Read),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(CredentialFile::default()),
            Err(error) => Err(AuthError::Io(error)),
        }
    }

    fn write(&self, file: &CredentialFile) -> Result<(), AuthError> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let text = toml::to_string_pretty(file).map_err(AuthError::Write)?;
        write_private(&self.path, &text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token() -> StoredToken {
        StoredToken {
            access_token: String::from("secret"),
            token_type: String::from("Bearer"),
            refresh_token: None,
            expires_at: Some(10),
            scope: Some(String::from("user:read")),
            client_id: Some(String::from("client-1")),
        }
    }

    fn store() -> (CredentialStore, PathBuf) {
        let directory = std::env::temp_dir().join(format!("usemcpkit-store-{}", std::process::id()));
        let unique = directory.join(format!("{:?}", std::thread::current().id()).replace(['(', ')'], ""));
        (CredentialStore::new(unique.join("credentials.toml")), unique)
    }

    #[test]
    fn an_empty_store_has_nothing() {
        let (store, _) = store();
        assert_eq!(store.token("cloudflare").expect("read"), None);
    }

    #[test]
    fn saves_and_reads_a_token_and_a_client() {
        let (store, directory) = store();
        store.save_token("cloudflare", token()).expect("save token");
        let client = StoredClient {
            client_id: String::from("id"),
            redirect_uri: String::from("http://127.0.0.1:1/callback"),
            details: None,
        };
        store
            .save_client("https://issuer", client.clone())
            .expect("save client");
        assert_eq!(store.token("cloudflare").expect("read"), Some(token()));
        assert_eq!(store.client("https://issuer").expect("read"), Some(client));
        fs::remove_dir_all(directory).expect("clean up");
    }

    #[test]
    fn a_client_without_details_writes_no_details() {
        let (store, directory) = store();
        let client = StoredClient {
            client_id: String::from("id"),
            redirect_uri: String::from("http://127.0.0.1:1/callback"),
            details: None,
        };
        store.save_client("https://issuer", client).expect("save");
        let text = fs::read_to_string(directory.join("credentials.toml")).expect("read");
        assert!(!text.contains("details"), "{text}");
        fs::remove_dir_all(directory).expect("clean up");
    }

    #[test]
    fn saves_replaces_and_removes_a_self_hosted_site() {
        let (store, directory) = store();
        let host = |version: &str| StoredHost {
            host: String::from("jira.cybernet.az"),
            token: String::from("secret"),
            version: String::from(version),
            mcp: false,
        };
        let site = SelfHostedSite::from([(String::from("jira"), host("9.4.3"))]);
        store.save_self_hosted("rovo", "cybernet", site).expect("save");
        store
            .save_self_hosted_product("rovo", "cybernet", "jira", host("10.0.1"))
            .expect("replace");
        let sites = store.self_hosted("rovo").expect("read");
        assert_eq!(sites["cybernet"]["jira"], host("10.0.1"));
        assert!(
            store
                .save_self_hosted_product("rovo", "other", "jira", host("1.0"))
                .is_err()
        );
        assert!(store.remove_self_hosted("rovo", "cybernet").expect("remove"));
        assert!(!store.remove_self_hosted("rovo", "cybernet").expect("remove again"));
        assert!(store.self_hosted("rovo").expect("read").is_empty());
        let text = fs::read_to_string(directory.join("credentials.toml")).expect("read");
        assert!(!text.contains("self_hosted"), "{text}");
        fs::remove_dir_all(directory).expect("clean up");
    }

    #[cfg(unix)]
    #[test]
    fn the_file_is_readable_only_by_its_owner() {
        use std::os::unix::fs::PermissionsExt;
        let (store, directory) = store();
        store.save_token("cloudflare", token()).expect("save");
        let mode = fs::metadata(directory.join("credentials.toml"))
            .expect("metadata")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
        fs::remove_dir_all(directory).expect("clean up");
    }
}
