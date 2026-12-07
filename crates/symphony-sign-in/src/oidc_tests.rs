use super::*;
use crate::stand_in::{self, CLIENT_ID, CLIENT_SECRET, CODE, Google, claims};

fn config() -> Oidc {
    Oidc {
        issuer: "https://tenant.example.auth0.com/".into(),
        client_id: CLIENT_ID.into(),
        client_secret: CLIENT_SECRET.into(),
    }
}
fn metadata() -> serde_json::Value {
    serde_json::json!({
        "issuer": config().issuer, "authorization_endpoint": "https://tenant.example.auth0.com/authorize",
        "token_endpoint": "https://tenant.example.auth0.com/oauth/token",
        "code_challenge_methods_supported": ["S256"], "response_types_supported": ["code"],
        "token_endpoint_auth_methods_supported": ["client_secret_post", "client_secret_basic"]
    })
}
#[test]
fn discovery_is_pinned_and_supports_required_flow() {
    let good = metadata();
    assert!(Provider::metadata(&config(), &good.to_string()).is_ok());
    for (key, bad) in [
        ("issuer", serde_json::json!("https://other.example/")),
        (
            "token_endpoint",
            serde_json::json!("https://other.example/token"),
        ),
        (
            "authorization_endpoint",
            serde_json::json!("http://tenant.example.auth0.com/authorize"),
        ),
        (
            "token_endpoint",
            serde_json::json!("https://tenant.example.auth0.com/token?override=true"),
        ),
        (
            "code_challenge_methods_supported",
            serde_json::json!(["plain"]),
        ),
        ("response_types_supported", serde_json::json!(["token"])),
        (
            "token_endpoint_auth_methods_supported",
            serde_json::json!(["none"]),
        ),
    ] {
        let mut value = good.clone();
        value[key] = bad;
        assert!(
            Provider::metadata(&config(), &value.to_string()).is_err(),
            "{key}"
        );
    }
    for bad in [
        "http://issuer.example/",
        "https://user@issuer.example/",
        "https://issuer.example/#bad",
        "https://issuer.example/?bad=1",
        "bad",
    ] {
        assert!(issuer(bad).is_err());
    }
    assert!(issuer("https://keycloak.example/realms/factory").is_ok());
    assert!(!format!("{:?}", config()).contains(CLIENT_SECRET));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn auth0_shaped_confidential_pkce_exchange_and_claim_refusals() {
    let fixture = Google::new().await;
    let config = config();
    let provider = Provider {
        authorize: "https://tenant.example.auth0.com/authorize".into(),
        token: fixture.token.clone(),
    };
    let (flow, _) = crate::flow::Seal::new()
        .unwrap()
        .begin("/", stand_in::now())
        .unwrap();
    let redirect = "https://factory.example/.sign-in/oidc-callback";
    let authorize = provider.authorize(&config, redirect, &flow);
    assert!(authorize.contains("code_challenge_method=S256"));
    assert!(!authorize.contains(CLIENT_SECRET));
    for (key, value) in [
        ("iss", serde_json::json!(config.issuer)),
        ("iss", serde_json::json!("https://attacker.example/")),
        ("aud", serde_json::json!("other-client")),
        ("nonce", serde_json::json!("another-flow")),
        ("exp", serde_json::json!(stand_in::now())),
        ("iat", serde_json::json!(stand_in::now() + 3600)),
        ("sub", serde_json::json!("")),
    ] {
        let mut c = claims(&flow.nonce);
        c["iss"] = serde_json::json!(config.issuer);
        c["sub"] = serde_json::json!("auth0|Alice");
        c[key] = value;
        fixture.signs_in(&flow.challenge(), redirect, &c);
        let result = provider.exchange(&config, redirect, CODE, &flow, stand_in::now(), "curl");
        if key == "iss" && c[key] == config.issuer {
            assert_eq!(
                result.unwrap(),
                format!(
                    "{}:{}",
                    crate::settings::hex(&Sha256::digest(config.issuer.as_bytes())),
                    crate::settings::hex(b"auth0|Alice")
                )
            );
        } else {
            assert!(result.is_err(), "{key}");
        }
    }
    fixture.signs_in(&flow.challenge(), redirect, &claims(&flow.nonce));
    assert!(
        provider
            .exchange(
                &config,
                redirect,
                "wrong-code",
                &flow,
                stand_in::now(),
                "curl"
            )
            .is_err()
    );
}

#[test]
fn mapping_preserves_case_and_issuer_without_accepting_email_or_roles() {
    let issuer = &config().issuer;
    assert_ne!(
        identity(issuer, "auth0|Alice"),
        identity(issuer, "auth0|alice")
    );
    assert_ne!(
        identity(issuer, "auth0|Alice"),
        identity("https://other.example/", "auth0|Alice")
    );
    assert!(
        identity(issuer, "auth0|Alice")
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b) || b == b':')
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn discovery_get_uses_local_fixture_and_refuses_bad_status_and_metadata() {
    use hyper::{Method, StatusCode};
    for (status, body, succeeds) in [
        (StatusCode::OK, metadata().to_string(), true),
        (StatusCode::BAD_GATEWAY, metadata().to_string(), false),
        (StatusCode::OK, "not JSON".into(), false),
    ] {
        let address = stand_in::serving(move |request| {
            assert_eq!(request.method(), Method::GET);
            assert_eq!(request.uri().path(), "/.well-known/openid-configuration");
            assert!(!request.headers().contains_key(hyper::header::AUTHORIZATION));
            let body = body.clone();
            async move { stand_in::answer(status, body) }
        })
        .await;
        let url = format!("http://{address}/.well-known/openid-configuration");
        assert_eq!(Provider::discover_at(&config(), &url).is_ok(), succeeds);
    }
}
