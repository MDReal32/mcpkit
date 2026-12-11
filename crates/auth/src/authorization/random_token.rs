use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

use super::consts::RANDOM_BYTES;
use crate::AuthError;

/// A random url-safe string for a state or a PKCE verifier.
pub fn random_token() -> Result<String, AuthError> {
    let mut bytes = [0_u8; RANDOM_BYTES];
    getrandom::fill(&mut bytes).map_err(|error| AuthError::Random(error.to_string()))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}
