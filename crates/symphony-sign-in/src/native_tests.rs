use super::*;

fn clients() -> Vec<NativeClient> {
    vec![NativeClient {
        client_id: "symphony-ios".into(),
        redirect_uris: vec!["com.example.symphony:/callback".into()],
    }]
}
fn query() -> String {
    form_urlencoded::Serializer::new(String::new())
        .append_pair("response_type", "code")
        .append_pair("client_id", "symphony-ios")
        .append_pair("redirect_uri", &clients()[0].redirect_uris[0])
        .append_pair("state", "random-state-1234567890")
        .append_pair(
            "code_challenge",
            &URL_SAFE_NO_PAD.encode(Sha256::digest("v".repeat(43).as_bytes())),
        )
        .append_pair("code_challenge_method", "S256")
        .finish()
}
fn who() -> Who {
    Who {
        service: "google",
        subject: "ana".into(),
    }
}
fn exchange(code: &str) -> String {
    form_urlencoded::Serializer::new(String::new())
        .append_pair("grant_type", "authorization_code")
        .append_pair("client_id", "symphony-ios")
        .append_pair("redirect_uri", &clients()[0].redirect_uris[0])
        .append_pair("code", code)
        .append_pair("code_verifier", &"v".repeat(43))
        .finish()
}
#[test]
fn exact_registered_redirects_and_s256_only() {
    let q = query();
    assert!(Authorization::parse(&q, &clients()).is_some());
    for bad in [
        q.replace("S256", "plain"),
        q.replace("symphony-ios", "other"),
        q.replace("callback", "evil"),
        format!("{q}&state=duplicate"),
        format!("{q}&access_token=hidden"),
        q.replace("random-state-1234567890", "tiny"),
        q.replace("code_challenge=", "code_challenge=%2B"),
    ] {
        assert!(Authorization::parse(&bad, &clients()).is_none(), "{bad}");
    }
    for good in [
        "com.example.symphony:/callback",
        "https://app.example.com/callback",
        "http://127.0.0.1:51921/callback",
        "http://[::1]:51921/callback",
    ] {
        assert!(redirect(good), "{good}");
    }
    for bad in [
        "javascript:alert(1)",
        "symphony:/callback",
        "http://evil.com/callback",
        "http://localhost:123/callback",
        "http://127.0.0.1/callback",
        "https://app.example.com/callback?x=1",
        "https://a@b/callback",
        "https://a/callback#bad",
        "com.example.app://callback",
        "https://a/%0d%0a",
        "https://a/",
    ] {
        assert!(!redirect(bad), "{bad}");
    }
}
#[test]
fn codes_bound_to_client_redirect_verifier_deadline_and_one_use() {
    for mutation in [0, 1, 2, 3, 4] {
        let mut n = Native::default();
        let code = n
            .issue(
                Authorization::parse(&query(), &clients()).unwrap(),
                who(),
                100,
            )
            .unwrap();
        let form = exchange(&code);
        let bad = match mutation {
            0 => form.replace("symphony-ios", "symphony-macos"),
            1 => form.replace("callback", "other"),
            2 => form.replace(&"v".repeat(43), &"w".repeat(43)),
            3 => form.clone(),
            _ => form.replace(&"v".repeat(43), "short"),
        };
        assert!(
            n.exchange(&bad, if mutation == 3 { 160 } else { 100 })
                .is_none()
        );
        assert!(n.exchange(&form, 100).is_none());
    }
    let mut n = Native::default();
    let code = n
        .issue(
            Authorization::parse(&query(), &clients()).unwrap(),
            who(),
            100,
        )
        .unwrap();
    let form = exchange(&code);
    let token = n.exchange(&form, 101).unwrap();
    assert_eq!(n.sessions.who(&token, 101), Some(who()));
    assert!(n.exchange(&form, 101).is_none());
    assert!(
        n.sessions
            .who(&token, 101 + crate::kept::SESSION_SECONDS)
            .is_none()
    );
    assert!(Native::default().sessions.who(&token, 101).is_none());
    assert!(Native::default().exchange(&form, 101).is_none());
    assert!(n.sessions.close(&token));
    assert!(n.sessions.who(&token, 101).is_none());
}
#[test]
fn expired_codes_pruned_and_capacity_is_bounded() {
    let mut n = Native::default();
    for _ in 0..MAX_CODES {
        assert!(
            n.issue(
                Authorization::parse(&query(), &clients()).unwrap(),
                who(),
                100
            )
            .is_some()
        );
    }
    assert!(
        n.issue(
            Authorization::parse(&query(), &clients()).unwrap(),
            who(),
            100
        )
        .is_none()
    );
    assert!(
        n.issue(
            Authorization::parse(&query(), &clients()).unwrap(),
            who(),
            160
        )
        .is_some()
    );
    assert_eq!(n.codes.len(), 1);
}

#[test]
fn success_and_cancel_callbacks_encode_state_and_factory_without_credentials() {
    let a = Authorization::parse(&query(), &clients()).unwrap();
    for (key, value) in [("code", "one-use-code"), ("error", "access_denied")] {
        let callback = a.callback(key, value, "https://factory.example");
        assert!(callback.starts_with("com.example.symphony:/callback?"));
        let fields = fields(
            callback.split_once('?').unwrap().1,
            &["code", "error", "state", "iss"],
        )
        .unwrap();
        assert_eq!(fields.len(), 3);
        assert_eq!(fields[key], value);
        assert_eq!(fields["state"], a.state);
        assert_eq!(fields["iss"], "https://factory.example");
        assert!(!fields.contains_key("access_token"));
    }
    assert!(fields(&"x".repeat(4097), &["x"]).is_none());
    assert!(
        Authorization::parse(
            &query().replace("response_type=code", "response_type=token"),
            &clients()
        )
        .is_none()
    );
}
