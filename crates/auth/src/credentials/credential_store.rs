use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use super::credential_file::CredentialFile;
use super::write_private::write_private;
use crate::{AuthError, StoredClient, StoredToken};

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
