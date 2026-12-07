//! Public native code + S256 exchange. Codes and sessions live only in this factory process.
//! Browser cookies never authenticate native requests and bearer sessions never authenticate a browser.
use crate::{kept::Kept, random::token, settings::NativeClient, word::Who};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest as _, Sha256};
use std::collections::HashMap;
use subtle::ConstantTimeEq as _;

pub(crate) const AUTHORIZE: &str = "/.sign-in/native/authorize";
pub(crate) const TOKEN: &str = "/.sign-in/native/token";
pub(crate) const REVOKE: &str = "/.sign-in/native/revoke";
const CODE_SECONDS: u64 = 60;
const MAX_CODES: usize = 1024;

/// An authorization request, validated before any callback is used.
#[derive(Clone)]
pub(crate) struct Authorization {
    pub(crate) client: String,
    pub(crate) redirect: String,
    pub(crate) state: String,
    pub(crate) challenge: String,
}

/// Reject duplicate and unknown parameters, including bearer credentials in URLs.
pub(crate) fn fields(query: &str, allowed: &[&str]) -> Option<HashMap<String, String>> {
    if query.len() > 4096 {
        return None;
    }
    let mut fields = HashMap::new();
    for (key, value) in form_urlencoded::parse(query.as_bytes()) {
        if !allowed.contains(&key.as_ref())
            || fields
                .insert(key.into_owned(), value.into_owned())
                .is_some()
        {
            return None;
        }
    }
    Some(fields)
}

impl Authorization {
    pub(crate) fn parse(query: &str, clients: &[NativeClient]) -> Option<Self> {
        let f = fields(
            query,
            &[
                "response_type",
                "client_id",
                "redirect_uri",
                "state",
                "code_challenge",
                "code_challenge_method",
            ],
        )?;
        let get = |name: &str| f.get(name).cloned();
        let a = Self {
            client: get("client_id")?,
            redirect: get("redirect_uri")?,
            state: get("state")?,
            challenge: get("code_challenge")?,
        };
        if get("response_type")?.as_str() != "code"
            || get("code_challenge_method")?.as_str() != "S256"
            || a.state.len() < 16
            || a.state.len() > 256
            || !a.state.bytes().all(|b| b.is_ascii_graphic())
            || URL_SAFE_NO_PAD.decode(&a.challenge).ok()?.len() != 32
            || !clients
                .iter()
                .any(|c| c.client_id == a.client && c.redirect_uris.contains(&a.redirect))
        {
            return None;
        }
        Some(a)
    }

    pub(crate) fn callback(&self, key: &str, value: &str, factory: &str) -> String {
        let query = form_urlencoded::Serializer::new(String::new())
            .append_pair(key, value)
            .append_pair("state", &self.state)
            .append_pair("iss", factory)
            .finish();
        format!("{}?{query}", self.redirect)
    }
}

/// Exact callbacks: HTTPS app links, explicit loopback ports or private reverse-domain schemes.
pub(crate) fn redirect(value: &str) -> bool {
    if value.len() > 512
        || !value.bytes().all(|b| b.is_ascii_graphic())
        || value.contains(['?', '#', '@', '%', '\\', '*'])
    {
        return false;
    }
    let Some((scheme, path)) = value.split_once(':') else {
        return false;
    };
    if scheme != "https" && scheme != "http" {
        // HTTP's Uri parser deliberately requires an authority for absolute URIs. RFC 8252
        // private schemes use a single slash and no authority, so validate those separately.
        return scheme.contains('.')
            && scheme
                .bytes()
                .next()
                .is_some_and(|b| b.is_ascii_lowercase())
            && scheme.split('.').all(|label| {
                !label.is_empty()
                    && !label.starts_with('-')
                    && !label.ends_with('-')
                    && label
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            })
            && path.starts_with('/')
            && !path.starts_with("//")
            && path.len() > 1;
    }
    let Ok(uri) = value.parse::<hyper::Uri>() else {
        return false;
    };
    if uri.path().is_empty() || uri.path() == "/" {
        return false;
    }
    match uri.scheme_str() {
        Some("https") => uri.host().is_some(),
        Some("http") => {
            matches!(uri.host(), Some("127.0.0.1" | "[::1]")) && uri.port_u16().is_some()
        }
        _ => false,
    }
}

struct Code {
    authorization: Authorization,
    who: Who,
    until: u64,
}
#[derive(Default)]
pub(crate) struct Native {
    codes: HashMap<[u8; 32], Code>,
    pub(crate) sessions: Kept,
}

impl Native {
    pub(crate) fn issue(
        &mut self,
        authorization: Authorization,
        who: Who,
        now: u64,
    ) -> Option<String> {
        self.codes.retain(|_, c| c.until > now);
        if self.codes.len() >= MAX_CODES {
            return None;
        }
        let id = token().ok()?;
        self.codes.insert(
            Sha256::digest(id.as_bytes()).into(),
            Code {
                authorization,
                who,
                until: now.saturating_add(CODE_SECONDS),
            },
        );
        Some(id)
    }

    pub(crate) fn exchange(&mut self, query: &str, now: u64) -> Option<String> {
        let f = fields(
            query,
            &[
                "grant_type",
                "client_id",
                "redirect_uri",
                "code",
                "code_verifier",
            ],
        )?;
        if f.get("grant_type")? != "authorization_code" {
            return None;
        }
        let id = f.get("code")?;
        // Consume even an invalid attempt: a code is never usable twice.
        let code = self
            .codes
            .remove(&<[u8; 32]>::from(Sha256::digest(id.as_bytes())))?;
        let verifier = f.get("code_verifier")?;
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
        if code.until <= now
            || f.get("client_id")? != &code.authorization.client
            || f.get("redirect_uri")? != &code.authorization.redirect
            || !(43..=128).contains(&verifier.len())
            || !verifier
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-._~".contains(&b))
            || !bool::from(
                challenge
                    .as_bytes()
                    .ct_eq(code.authorization.challenge.as_bytes()),
            )
        {
            return None;
        }
        self.sessions.open(code.who, now).ok()
    }
}

#[cfg(test)]
#[path = "native_tests.rs"]
mod tests;
