//! HTTP native transport. Native hosts, never renderer JS, own the verifier and bearer.
use super::*;
use crate::native::{self, Authorization};

impl Front {
    /// Native bearer authentication is explicit, never a fallback to browser cookies.
    pub(super) fn native_who(&self, headers: &HeaderMap) -> Option<Who> {
        let token = self.native_bearer(headers)?;
        self.native
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .sessions
            .who(token, now())
    }

    pub(super) fn native_bearer<'a>(&self, headers: &'a HeaderMap) -> Option<&'a str> {
        if self.settings.native.is_empty()
            || headers.get_all(header::AUTHORIZATION).iter().count() != 1
            || headers.contains_key(header::COOKIE)
            || headers.contains_key(FETCH_MODE)
            || headers.get(header::ORIGIN)?.as_bytes() != self.settings.origin.as_bytes()
        {
            return None;
        }
        let token = headers
            .get(header::AUTHORIZATION)?
            .to_str()
            .ok()?
            .strip_prefix("Bearer ")?;
        (token.len() == 43
            && token
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'))
        .then_some(token)
    }

    pub(super) async fn native_answer(&self, request: Request<Incoming>) -> Response<Body> {
        if self.settings.native.is_empty() {
            return plain(StatusCode::NOT_FOUND, "Not Found\n");
        }
        let path = request.uri().path();
        if path == native::AUTHORIZE {
            return self.native_authorize(&request);
        }
        if request.method() != Method::POST {
            return not_allowed("POST");
        }
        if request.uri().query().is_some() {
            return native_error();
        }
        if path == native::REVOKE {
            let Some(token) = self.native_bearer(request.headers()) else {
                return native_error();
            };
            self.native
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .sessions
                .close(token);
            return empty(StatusCode::NO_CONTENT);
        }
        // This endpoint is a native back-channel, with no browser cookie, fetch metadata or
        // CORS response. Origin is required to bind the app's selected factory explicitly.
        if request.headers().contains_key(header::COOKIE)
            || request.headers().contains_key(FETCH_MODE)
            || request.headers().contains_key(header::AUTHORIZATION)
            || request
                .headers()
                .get(header::ORIGIN)
                .map(HeaderValue::as_bytes)
                != Some(self.settings.origin.as_bytes())
            || request
                .headers()
                .get(header::CONTENT_TYPE)
                .map(HeaderValue::as_bytes)
                != Some(b"application/x-www-form-urlencoded")
        {
            return native_error();
        }
        let collected = http_body_util::Limited::new(request.into_body(), 4096)
            .collect()
            .await;
        let Ok(body) = collected else {
            return native_error();
        };
        let bytes = body.to_bytes();
        let Ok(form) = std::str::from_utf8(&bytes) else {
            return native_error();
        };
        let token = self
            .native
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .exchange(form, now());
        let Some(token) = token else {
            return native_error();
        };
        let mut response = empty(StatusCode::OK);
        insert(
            response.headers_mut(),
            header::CONTENT_TYPE,
            "application/json",
        );
        *response.body_mut() = Full::new(Bytes::from(
            serde_json::json!({
                "access_token": token, "token_type": "Bearer", "expires_in": SESSION_SECONDS,
                "factory": self.settings.origin,
            })
            .to_string(),
        ))
        .map_err(never)
        .boxed_unsync();
        response
    }

    fn native_authorize(&self, request: &Request<Incoming>) -> Response<Body> {
        if !matches!(*request.method(), Method::GET | Method::POST) {
            return not_allowed("GET, POST");
        }
        if request
            .uri()
            .path_and_query()
            .is_none_or(|p| p.as_str().len() > crate::flow::TO_BYTES)
        {
            return native_error();
        }
        let Some(authorization) = Authorization::parse(
            request.uri().query().unwrap_or_default(),
            &self.settings.native,
        ) else {
            return native_error();
        };
        if request.headers().contains_key(header::AUTHORIZATION) {
            return native_error();
        }
        let Some(who) = self.session(request.headers()) else {
            if request.method() == Method::POST {
                return native_error();
            }
            return self.unsigned(request);
        };
        if request.method() == Method::GET {
            let app = match authorization.client.as_str() {
                "symphony-ios" => "Symphony for iOS",
                "symphony-macos" => "Symphony for macOS",
                client => client,
            };
            return html(
                StatusCode::OK,
                "Connect app",
                &format!(
                    "<p>App: {}</p><p>Factory: {}</p><form method=\"post\"><button>Connect with your existing project access</button></form><p><a href=\"{}\">Cancel</a></p>",
                    escaped(app),
                    escaped(&self.settings.origin),
                    escaped(&authorization.callback(
                        "error",
                        "access_denied",
                        &self.settings.origin
                    ))
                ),
            );
        }
        if request
            .headers()
            .get(header::ORIGIN)
            .map(HeaderValue::as_bytes)
            != Some(self.settings.origin.as_bytes())
        {
            return native_error();
        }
        let callback = authorization.clone();
        let code = self
            .native
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .issue(authorization, who, now());
        let Some(code) = code else {
            return plain(StatusCode::SERVICE_UNAVAILABLE, "Service Unavailable\n");
        };
        let mut response = empty(StatusCode::SEE_OTHER);
        insert(
            response.headers_mut(),
            header::LOCATION,
            &callback.callback("code", &code, &self.settings.origin),
        );
        response
    }
}

fn native_error() -> Response<Body> {
    let mut response = plain(StatusCode::BAD_REQUEST, "{\"error\":\"invalid_request\"}\n");
    insert(
        response.headers_mut(),
        header::CONTENT_TYPE,
        "application/json",
    );
    response
}
