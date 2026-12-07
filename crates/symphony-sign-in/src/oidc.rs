//! Opt-in Auth0 or self-hosted OIDC, brokered over the existing confidential TLS boundary.
//! Discovery is pinned to the configured issuer; no request supplies an issuer or endpoint.
use crate::{
    curl,
    flow::Flow,
    google,
    settings::{Client, Oidc, Secret},
};
use serde::Deserialize;
use sha2::{Digest as _, Sha256};

#[derive(Clone, Debug)]
pub(crate) struct Provider {
    authorize: String,
    token: String,
}

/// A configured HTTPS issuer, including a realm path, without query, userinfo or fragment.
pub(crate) fn issuer(value: &str) -> Result<(), String> {
    let uri = value
        .parse::<hyper::Uri>()
        .map_err(|_redacted| "OIDC issuer needs HTTPS")?;
    if uri.scheme_str() != Some("https")
        || uri.host().is_none()
        || uri.authority().is_none_or(|a| a.as_str().contains('@'))
        || uri.query().is_some()
        || value.contains('#')
        || !value.bytes().all(|b| b.is_ascii_graphic())
    {
        return Err("OIDC issuer needs HTTPS without userinfo, query or fragment".into());
    }
    Ok(())
}

impl Provider {
    #[cfg(test)]
    pub(crate) fn stand_in(token: &str) -> Self {
        Self {
            authorize: "https://tenant.example.auth0.com/authorize".into(),
            token: token.into(),
        }
    }

    /// Discover only from the operator's issuer. Cross-origin endpoints are refused.
    pub(crate) fn discover(config: &Oidc) -> Result<Self, String> {
        issuer(&config.issuer)?;
        let url = format!(
            "{}/.well-known/openid-configuration",
            config.issuer.trim_end_matches('/')
        );
        Self::discover_at(config, &url)
    }

    fn discover_at(config: &Oidc, url: &str) -> Result<Self, String> {
        let answer = curl::get("curl", url, &["Accept: application/json"], &[])
            .map_err(|_redacted| "OIDC discovery did not answer")?;
        if answer.status != 200 {
            return Err("OIDC discovery did not answer 200".into());
        }
        Self::metadata(config, &answer.body)
    }

    fn metadata(config: &Oidc, body: &str) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct Discovery {
            issuer: String,
            authorization_endpoint: String,
            token_endpoint: String,
            code_challenge_methods_supported: Vec<String>,
            response_types_supported: Vec<String>,
            token_endpoint_auth_methods_supported: Vec<String>,
        }
        let d: Discovery =
            serde_json::from_str(body).map_err(|_redacted| "OIDC discovery is malformed")?;
        let authority = |v: &str| {
            v.parse::<hyper::Uri>()
                .ok()
                .and_then(|u| u.authority().cloned())
        };
        if d.issuer != config.issuer
            || !d
                .code_challenge_methods_supported
                .iter()
                .any(|v| v == "S256")
            || !d.response_types_supported.iter().any(|v| v == "code")
            || !d
                .token_endpoint_auth_methods_supported
                .iter()
                .any(|v| v == "client_secret_post")
        {
            return Err(
                "OIDC discovery issuer or code/S256/client_secret_post support does not match"
                    .into(),
            );
        }
        for endpoint in [&d.authorization_endpoint, &d.token_endpoint] {
            issuer(endpoint)?;
            if authority(endpoint) != authority(&config.issuer) {
                return Err("OIDC discovery endpoint is outside its issuer origin".into());
            }
        }
        Ok(Self {
            authorize: d.authorization_endpoint,
            token: d.token_endpoint,
        })
    }

    pub(crate) fn authorize(&self, config: &Oidc, redirect: &str, flow: &Flow) -> String {
        let query = form_urlencoded::Serializer::new(String::new())
            .append_pair("response_type", "code")
            .append_pair("client_id", &config.client_id)
            .append_pair("redirect_uri", redirect)
            .append_pair("scope", "openid")
            .append_pair("state", &flow.state)
            .append_pair("nonce", &flow.nonce)
            .append_pair("code_challenge", &flow.challenge())
            .append_pair("code_challenge_method", "S256")
            .finish();
        format!("{}?{query}", self.authorize)
    }

    pub(crate) fn subject(
        &self,
        config: &Oidc,
        redirect: &str,
        code: &str,
        flow: &Flow,
        now: u64,
    ) -> Result<String, String> {
        self.exchange(config, redirect, code, flow, now, "curl")
    }

    fn exchange(
        &self,
        config: &Oidc,
        redirect: &str,
        code: &str,
        flow: &Flow,
        now: u64,
        program: &str,
    ) -> Result<String, String> {
        // OIDC Core 3.1.3.7 permits TLS token-endpoint validation for this confidential code
        // exchange. Never accept an externally supplied ID/access token at this boundary.
        let client = Client {
            id: config.client_id.clone(),
            secret: Secret::new(config.client_secret.clone()),
        };
        let token = google::Provider::endpoint(&self.token, program)
            .exchange(&client, redirect, code, &flow.verifier)
            .map_err(|_redacted| "OIDC code exchange failed")?;
        let sub = google::checked_subject(&token, &client.id, &flow.nonce, now, &[&config.issuer])
            .map_err(|_redacted| "OIDC ID token claims refused")?;
        // Profiles match ASCII case insensitively. Encode exact issuer+subject bytes so two
        // case-distinct subjects never become one profile, and changing issuers transfers no grant.
        Ok(identity(&config.issuer, &sub))
    }
}

fn identity(issuer: &str, sub: &str) -> String {
    format!(
        "{}:{}",
        crate::settings::hex(&Sha256::digest(issuer.as_bytes())),
        crate::settings::hex(sub.as_bytes())
    )
}

#[cfg(test)]
#[path = "oidc_tests.rs"]
mod tests;
