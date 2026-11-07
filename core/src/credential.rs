//! The credential the user pastes: Steam's web API token or a Web API key (02 §1).

use std::fmt;

use base64::Engine as _;
use base64::alphabet;
use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};

use crate::steam_id::SteamId64;
use crate::time::UnixMs;

/// A secret string. It never shows in `Debug` output, so it cannot reach a log by
/// accident (02 CR-7, 07 S8).
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Secret(String);

impl Secret {
    /// Wraps a secret.
    #[must_use]
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// The secret itself, for the request that needs it.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(***)")
    }
}

/// What a token says about itself: its account and its expiry (02 CR-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TokenInfo {
    /// The account the token belongs to, its `sub`.
    pub steam_id: SteamId64,
    /// When the token stops working, its `exp`.
    pub expires_at: UnixMs,
}

impl TokenInfo {
    /// Whether the token has expired at `now`: from the very millisecond of its `exp` on.
    /// 0.9.7 drew this line at three slightly different places (02, smell 19).
    #[must_use]
    pub fn is_expired(&self, now: UnixMs) -> bool {
        now >= self.expires_at
    }
}

/// Which kind of credential carries a request (06 §1.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialKind {
    /// The day's web API token.
    Token,
    /// A Web API key.
    Key,
}

/// A credential the app can ask Steam with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Credential {
    /// A Steam Web API key: 32 letters and digits.
    Key(Secret),
    /// The day's web API token from Steam's store page, with what it says about itself.
    Token {
        /// The token itself.
        token: Secret,
        /// Its account and expiry.
        info: TokenInfo,
    },
}

impl Credential {
    /// Reads a credential from the field's text, the way Steam's token page shows it or
    /// bare (02 CR-1, CR-2).
    ///
    /// A token counts only when its payload names the account and the expiry. 0.9.7 took
    /// any three dot-separated runs, and the account panel then promised an account id it
    /// could not read (02, smell 11).
    #[must_use]
    pub fn from_input(text: &str) -> Option<Self> {
        let value = extract(text);
        if is_key_shaped(&value) {
            return Some(Self::Key(Secret::new(value)));
        }
        let info = token_info(&value)?;
        Some(Self::Token {
            token: Secret::new(value),
            info,
        })
    }

    /// Whether this is a token or a key.
    #[must_use]
    pub const fn kind(&self) -> CredentialKind {
        match self {
            Self::Key(_) => CredentialKind::Key,
            Self::Token { .. } => CredentialKind::Token,
        }
    }

    /// The credential as Steam receives it.
    #[must_use]
    pub fn secret(&self) -> &Secret {
        match self {
            Self::Key(key) => key,
            Self::Token { token, .. } => token,
        }
    }

    /// Whether the credential has expired at `now`. A key never does (02 EX-1).
    #[must_use]
    pub fn is_expired(&self, now: UnixMs) -> bool {
        match self {
            Self::Key(_) => false,
            Self::Token { info, .. } => info.is_expired(now),
        }
    }
}

/// The credential inside what the user pasted (02 CR-1): the token from the JSON that
/// Steam's token page shows, else the text itself. Either way, trimmed.
#[must_use]
pub fn extract(text: &str) -> String {
    let text = text.trim();
    serde_json::from_str::<serde_json::Value>(text)
        .ok()
        .and_then(|json| {
            json.get("data")?
                .get("webapi_token")?
                .as_str()
                .map(str::trim)
                .filter(|token| !token.is_empty())
                .map(str::to_owned)
        })
        .unwrap_or_else(|| text.to_owned())
}

/// A Web API key's shape: 32 letters and digits, either case (02 CR-2).
fn is_key_shaped(value: &str) -> bool {
    value.len() == 32 && value.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

/// A token's shape: three dot-separated runs of letters, digits, `_` and `-` (02 CR-2).
fn token_parts(value: &str) -> Option<[&str; 3]> {
    let mut parts = value.split('.');
    let parts = [parts.next()?, parts.next()?, parts.next()?];
    let well_formed = value.split('.').count() == 3
        && parts.iter().all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
        });
    well_formed.then_some(parts)
}

/// Base64url, padded or not, as a JWT's parts are written.
const BASE64URL: GeneralPurpose = GeneralPurpose::new(
    &alphabet::URL_SAFE,
    GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent),
);

/// The account and expiry in a token's payload; its signature and audience are not
/// checked (02 CR-3).
fn token_info(value: &str) -> Option<TokenInfo> {
    let [_, payload, _] = token_parts(value)?;
    let payload: serde_json::Value =
        serde_json::from_slice(&BASE64URL.decode(payload).ok()?).ok()?;
    let steam_id = SteamId64::parse(payload.get("sub")?.as_str()?)?;
    let expires = payload.get("exp")?.as_i64()?;
    Some(TokenInfo {
        steam_id,
        expires_at: UnixMs::from_secs(expires),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEAM_ID: &str = "76561198000000001";
    const API_KEY: &str = "ABCDEF0123456789ABCDEF0123456789";

    /// A token whose payload carries `claims`, base64url-encoded like Steam's own.
    fn token_with(claims: &serde_json::Value) -> String {
        let engine = base64::engine::general_purpose::URL_SAFE_NO_PAD;
        [
            engine.encode(r#"{"alg":"EdDSA","typ":"JWT"}"#),
            engine.encode(claims.to_string()),
            "c2lnbmF0dXJl".to_owned(),
        ]
        .join(".")
    }

    fn token() -> String {
        token_with(&serde_json::json!({ "sub": STEAM_ID, "exp": 2_000_000_000 }))
    }

    fn pasted_json(token: &str) -> String {
        serde_json::json!({ "success": 1, "data": { "webapi_token": token } }).to_string()
    }

    // spec: 02 CR-1
    #[test]
    fn takes_the_token_out_of_the_json_steam_shows() {
        let token = token();
        assert_eq!(extract(&pasted_json(&token)), token);
        assert_eq!(extract(&format!("  {}\n", pasted_json(&token))), token);
    }

    // spec: 02 CR-1
    #[test]
    fn passes_a_bare_token_or_key_through_trimmed() {
        let token = token();
        assert_eq!(extract(&token), token);
        assert_eq!(extract(&format!(" {API_KEY} ")), API_KEY);
        assert_eq!(
            extract(r#"{"data":{"webapi_token":""}}"#),
            r#"{"data":{"webapi_token":""}}"#
        );
    }

    // spec: 02 CR-2
    #[test]
    fn tells_keys_and_tokens_apart() {
        assert!(matches!(
            Credential::from_input(API_KEY),
            Some(Credential::Key(_))
        ));
        assert!(matches!(
            Credential::from_input(&API_KEY.to_lowercase()),
            Some(Credential::Key(_))
        ));
        assert!(matches!(
            Credential::from_input(&token()),
            Some(Credential::Token { .. })
        ));
        assert!(matches!(
            Credential::from_input(&pasted_json(&token())),
            Some(Credential::Token { .. })
        ));
    }

    // spec: 02 CR-2
    #[test]
    fn anything_else_is_no_credential() {
        for text in [
            "",
            "not a credential",
            "ABCDEF0123456789ABCDEF012345678",
            "ABCDEF0123456789ABCDEF01234567890",
            "ABCDEF0123456789ABCDEF012345678!",
            "a.b.c",
            "a..c",
            "a.b.c.d",
        ] {
            assert_eq!(Credential::from_input(text), None, "{text:?}");
        }
    }

    // spec: 02 CR-3
    #[test]
    fn reads_the_account_and_the_expiry_of_a_token() {
        let Some(Credential::Token { info, .. }) = Credential::from_input(&token()) else {
            panic!("a token");
        };
        assert_eq!(info.steam_id, SteamId64::parse(STEAM_ID).unwrap());
        assert_eq!(info.expires_at, UnixMs(2_000_000_000_000));
    }

    // spec: 02 CR-3
    #[test]
    fn decodes_base64url_payloads_that_plain_base64_cannot() {
        let engine = base64::engine::general_purpose::URL_SAFE_NO_PAD;
        let claims = (0..10_000)
            .map(|i| {
                serde_json::json!({
                    "sub": STEAM_ID,
                    "exp": 2_000_000_000,
                    "jti": format!("{}{i}", "ÿ".repeat(i % 7)),
                })
            })
            .find(|claims| engine.encode(claims.to_string()).contains(['-', '_']))
            .unwrap();
        assert!(matches!(
            Credential::from_input(&token_with(&claims)),
            Some(Credential::Token { .. })
        ));
    }

    // spec: 02 CR-3
    #[test]
    fn a_token_that_does_not_name_its_account_and_expiry_is_no_credential() {
        for claims in [
            serde_json::json!({ "exp": 2_000_000_000 }),
            serde_json::json!({ "sub": STEAM_ID }),
            serde_json::json!({ "sub": "not an id", "exp": 2_000_000_000 }),
            serde_json::json!({ "sub": STEAM_ID, "exp": "soon" }),
        ] {
            assert_eq!(
                Credential::from_input(&token_with(&claims)),
                None,
                "{claims}"
            );
        }
    }

    // spec: 02 EX-1, 02 EX-2, 02 VA-2, 02 SV-2
    #[test]
    fn a_token_expires_at_its_exp_and_a_key_never() {
        let token = Credential::from_input(&token()).unwrap();
        let exp = UnixMs(2_000_000_000_000);
        assert!(!token.is_expired(UnixMs(exp.0 - 1)));
        assert!(token.is_expired(exp));
        assert!(token.is_expired(UnixMs(exp.0 + 1)));
        assert!(
            !Credential::from_input(API_KEY)
                .unwrap()
                .is_expired(UnixMs(i64::MAX))
        );
    }

    // spec: 02 CR-7, 07 S8
    #[test]
    fn a_secret_never_shows_in_debug_output() {
        let credential = Credential::from_input(API_KEY).unwrap();
        let shown = format!("{credential:?}");
        assert!(!shown.contains(API_KEY), "{shown}");
        assert_eq!(credential.secret().expose(), API_KEY);
    }
}
