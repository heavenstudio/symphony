//! Both clients exercise the same HTTP contract; UI and secure-storage adapters belong to their owners.
use super::*;
use crate::native::{AUTHORIZE, REVOKE, TOKEN};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

fn authorize(client: &str, redirect: &str) -> String {
    let query = form_urlencoded::Serializer::new(String::new())
        .append_pair("response_type", "code")
        .append_pair("client_id", client)
        .append_pair("redirect_uri", redirect)
        .append_pair("state", "native-random-state-123456")
        .append_pair("code_challenge_method", "S256")
        .append_pair(
            "code_challenge",
            &URL_SAFE_NO_PAD.encode(Sha256::digest("v".repeat(43).as_bytes())),
        )
        .finish();
    format!("{AUTHORIZE}?{query}")
}
fn form(code: &str, client: &str, redirect: &str) -> String {
    form_urlencoded::Serializer::new(String::new())
        .append_pair("grant_type", "authorization_code")
        .append_pair("client_id", client)
        .append_pair("redirect_uri", redirect)
        .append_pair("code", code)
        .append_pair("code_verifier", &"v".repeat(43))
        .finish()
}
fn query_of(url: &str) -> BTreeMap<String, String> {
    form_urlencoded::parse(url.split_once('?').unwrap().1.as_bytes())
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect()
}

fn assert_consent(bytes: &[u8], client: &str, origin: &str) {
    let body = std::str::from_utf8(bytes).unwrap();
    let app = if client == "symphony-ios" {
        "Symphony for iOS"
    } else {
        "Symphony for macOS"
    };
    assert!(body.contains(&format!("<p>App: {app}</p>")));
    assert!(body.contains(&format!("<p>Factory: {origin}</p>")));
    assert!(body.contains("<button>Connect with your existing project access</button>"));
    assert!(body.contains("access_denied"));
}

async fn connect(t: &Through, client: &str, redirect: &str, oidc: bool) -> (String, String) {
    let path = authorize(client, redirect);
    let begun = t.begin(&path).await;
    let mut c = claims(&begun.query["nonce"]);
    let callback = if oidc {
        "/.sign-in/oidc-callback"
    } else {
        CALLBACK
    };
    if oidc {
        c["iss"] = serde_json::json!("https://tenant.example.auth0.com/");
        c["sub"] = serde_json::json!("auth0|Alice");
    }
    t.google.signs_in(
        &begun.query["code_challenge"],
        &format!("{}{callback}", t.origin),
        &c,
    );
    let back = t
        .get(
            &format!("{callback}?state={}&code={}", begun.state(), enc(CODE)),
            &[("cookie", &begun.cookie)],
        )
        .await;
    assert_eq!(back.status(), StatusCode::SEE_OTHER, "{}", t.log());
    assert_eq!(
        header_of(&back, header::LOCATION).unwrap(),
        format!("{}{path}", t.origin)
    );
    let cookie = cookies(&back)[0].split(';').next().unwrap().to_string();
    let consent = t.get(&path, &[("cookie", &cookie)]).await;
    assert_eq!(consent.status(), StatusCode::OK);
    assert!(!consent.headers().contains_key(header::LOCATION));
    assert_consent(consent.body(), client, &t.origin);
    let csrf = t
        .ask(
            Method::POST,
            &path,
            &[("cookie", &cookie), ("origin", "https://evil.example")],
            "",
        )
        .await;
    assert_eq!(csrf.status(), StatusCode::BAD_REQUEST);
    let approved = t
        .ask(
            Method::POST,
            &path,
            &[("cookie", &cookie), ("origin", &t.origin)],
            "",
        )
        .await;
    assert_eq!(approved.status(), StatusCode::SEE_OTHER);
    let callback = header_of(&approved, header::LOCATION).unwrap();
    assert!(callback.starts_with(&format!("{redirect}?")));
    let q = query_of(&callback);
    assert_eq!(q["state"], "native-random-state-123456");
    assert_eq!(q["iss"], t.origin);
    assert!(!q.contains_key("access_token"));
    let form = form(&q["code"], client, redirect);
    let response = t
        .ask(
            Method::POST,
            TOKEN,
            &[
                ("origin", &t.origin),
                ("content-type", "application/x-www-form-urlencoded"),
            ],
            form.clone(),
        )
        .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        header_of(&response, header::CACHE_CONTROL).unwrap(),
        "no-store"
    );
    let json: serde_json::Value = serde_json::from_slice(response.body()).unwrap();
    assert_eq!(json["factory"], t.origin);
    assert_eq!(json["token_type"], "Bearer");
    assert_eq!(json["expires_in"], SESSION_SECONDS);
    let token = json["access_token"].as_str().unwrap().to_string();
    assert!(!t.log().contains(&token));
    assert!(!t.log().contains(&q["code"]));
    let replay = t
        .ask(
            Method::POST,
            TOKEN,
            &[
                ("origin", &t.origin),
                ("content-type", "application/x-www-form-urlencoded"),
            ],
            form,
        )
        .await;
    assert_eq!(replay.status(), StatusCode::BAD_REQUEST);
    (token, cookie)
}

#[tokio::test]
async fn ios_and_macos_transport_login_read_write_revoke_and_factory_isolation() {
    for (client, redirect, oidc) in [
        ("symphony-ios", "com.example.symphony:/callback", false),
        ("symphony-macos", "http://127.0.0.1:51921/callback", true),
    ] {
        let t = Through::native_with(ORIGIN, true, oidc).await;
        let (token, cookie) = connect(&t, client, redirect, oidc).await;
        let bearer = format!("Bearer {token}");
        let headers = [
            ("authorization", bearer.as_str()),
            ("origin", t.origin.as_str()),
        ];
        let read = t.get("/project/read", &headers).await;
        assert_eq!(read.status(), StatusCode::OK);
        let signed = String::from_utf8(read.body().to_vec()).unwrap();
        if oidc {
            assert!(signed.contains("oidc:"));
            assert!(!signed.contains("google:"));
        } else {
            assert!(signed.contains(ANA));
        }
        let write = t
            .ask(Method::POST, "/project/write", &headers, "native body")
            .await;
        assert_eq!(write.status(), StatusCode::OK);
        let other = Through::native_with("https://other.example", true, false).await;
        assert_eq!(
            other
                .get(
                    "/project/read",
                    &[("authorization", &bearer), ("origin", &other.origin)]
                )
                .await
                .status(),
            StatusCode::UNAUTHORIZED
        );
        for invalid in [
            vec![
                ("authorization", bearer.as_str()),
                ("origin", other.origin.as_str()),
            ],
            vec![
                ("authorization", &bearer),
                ("origin", &t.origin),
                ("cookie", &cookie),
            ],
            vec![
                ("authorization", &bearer),
                ("origin", &t.origin),
                ("sec-fetch-mode", "cors"),
            ],
            vec![
                ("authorization", &bearer),
                ("authorization", &bearer),
                ("origin", &t.origin),
            ],
            vec![("authorization", "Bearer invalid"), ("cookie", &cookie)],
        ] {
            assert_eq!(
                t.get("/project/read", &invalid).await.status(),
                StatusCode::UNAUTHORIZED
            );
        }
        let revoked = t.ask(Method::POST, REVOKE, &headers, "").await;
        assert_eq!(revoked.status(), StatusCode::NO_CONTENT);
        assert_eq!(
            t.get("/project/read", &headers).await.status(),
            StatusCode::UNAUTHORIZED
        );
        // Revoking a native session does not silently consume the browser's independent session.
        assert_eq!(
            t.get("/project/read", &[("cookie", &cookie)])
                .await
                .status(),
            StatusCode::OK
        );
    }
}

#[tokio::test]
async fn native_endpoints_are_opt_in_and_bad_redirects_never_leave_factory() {
    let t = Through::new().await;
    assert_eq!(t.get(AUTHORIZE, &[]).await.status(), StatusCode::NOT_FOUND);
    let t = Through::native_with(ORIGIN, true, false).await;
    let path = authorize("symphony-ios", "https://evil.example/callback");
    let response = t.get(&path, &[]).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert!(!response.headers().contains_key(header::LOCATION));
    assert_eq!(
        t.get(TOKEN, &[]).await.status(),
        StatusCode::METHOD_NOT_ALLOWED
    );
    assert_eq!(
        t.ask(Method::POST, TOKEN, &[], "access_token=hidden")
            .await
            .status(),
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        t.ask(Method::POST, REVOKE, &[], "").await.status(),
        StatusCode::BAD_REQUEST
    );
}

#[tokio::test(start_paused = true)]
async fn native_streams_end_on_revocation_and_expiry() {
    let mut kept = Kept::default();
    let token = kept.open(ana(), 100).unwrap();
    let (signal, until) = kept.lease(&token, 100).unwrap();
    let opened = Instant::now();
    let ends = Ends::Session(signal, opened + Duration::from_secs(until - 100));
    kept.close(&token);
    assert!(ends.bound(opened, std::future::ready(())).await.is_none());
    assert!(
        ends.bound(opened, std::future::pending::<()>())
            .await
            .is_none()
    );
    let token = kept.open(ana(), 100).unwrap();
    let (signal, _) = kept.lease(&token, 100).unwrap();
    let ends = Ends::Session(signal, opened + Duration::from_secs(1));
    assert!(
        ends.bound(opened, std::future::pending::<()>())
            .await
            .is_none()
    );
}

#[tokio::test]
async fn native_sse_and_upgraded_socket_are_authenticated_and_end_on_revoke() {
    let t = Through::native_with(ORIGIN, true, false).await;
    let (token, _) = connect(&t, "symphony-ios", "com.example.symphony:/callback", false).await;
    let bearer = format!("Bearer {token}");
    let request = Request::get("/feed")
        .header("authorization", &bearer)
        .header("origin", ORIGIN)
        .header("accept", "text/event-stream")
        .body(text(""))
        .unwrap();
    let response = crate::stand_in::open(t.address, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let mut body = response.into_body();
    let frame = tokio::time::timeout(BACKSTOP, body.frame())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert_eq!(frame.into_data().unwrap(), format!("data: {ANA}\n\n"));
    let mut socket = TcpStream::connect(t.address).await.unwrap();
    let handshake = format!(
        "GET /socket HTTP/1.1\r\nHost: board.example.com\r\nAuthorization: {bearer}\r\nOrigin: {ORIGIN}\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n"
    );
    socket.write_all(handshake.as_bytes()).await.unwrap();
    let mut read = Vec::new();
    let mut buffer = [0; 1024];
    tokio::time::timeout(BACKSTOP, async {
        while !String::from_utf8_lossy(&read).ends_with(&format!("{ANA}\n")) {
            let n = socket.read(&mut buffer).await.unwrap();
            assert_ne!(n, 0);
            read.extend_from_slice(&buffer[..n]);
        }
    })
    .await
    .unwrap();
    assert!(read.starts_with(b"HTTP/1.1 101 "));
    socket.write_all(b"ping").await.unwrap();
    let mut echo = [0; 4];
    tokio::time::timeout(BACKSTOP, socket.read_exact(&mut echo))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(&echo, b"ping");
    assert_eq!(
        t.ask(
            Method::POST,
            REVOKE,
            &[("authorization", &bearer), ("origin", ORIGIN)],
            ""
        )
        .await
        .status(),
        StatusCode::NO_CONTENT
    );
    assert!(
        tokio::time::timeout(BACKSTOP, body.frame())
            .await
            .unwrap()
            .is_none()
    );
    let end = tokio::time::timeout(BACKSTOP, socket.read(&mut buffer))
        .await
        .unwrap();
    assert!(matches!(end, Ok(0) | Err(_)));
    for heard in t.server.heard() {
        assert_eq!(heard.who.as_deref(), Ok(ANA));
        assert!(!heard.headers.contains_key(header::AUTHORIZATION));
        assert!(!heard.headers.contains_key(header::COOKIE));
    }
}

#[tokio::test]
async fn all_three_providers_are_offered_only_when_explicitly_configured() {
    let t = Through::native_with(ORIGIN, true, true).await;
    let mut settings = t.front.settings.clone();
    settings.google = Some(Client {
        id: CLIENT_ID.into(),
        secret: settings::Secret::stand_in(CLIENT_SECRET),
    });
    settings.github = Some(crate::stand_in::github_client());
    let front = Front::new(settings, key(), t.front.providers.clone(), t.log.clone()).unwrap();
    let (_, address) = listening(front).await;
    let request = Request::get("/")
        .header("sec-fetch-mode", "navigate")
        .body(text(""))
        .unwrap();
    let response = send(address, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = String::from_utf8(response.body().to_vec()).unwrap();
    for label in [
        "Sign in with Google",
        "Sign in with GitHub",
        "Sign in with OpenID Connect",
    ] {
        assert!(body.contains(label));
    }
    assert_eq!(body.matches("<a ").count(), 3);
    assert!(!body.contains(CLIENT_SECRET));
}
