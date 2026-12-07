# Native remote factory sign-in

The iOS and desktop native hosts connect through `symphony-sign-in`, the same gateway that
signs browser requests ([SIGN_IN_SERVICE](SIGN_IN_SERVICE.md)). The factory's HTTPS origin is
the credential scope. A local factory continues under its device identity without a provider,
a network connection or a remote session. Selecting another factory never transfers a grant.

## Operator configuration

Keep the gateway and server key/origin configuration in [SIGN_IN_SERVICE](SIGN_IN_SERVICE.md).
Native clients are disabled until the operator registers their public client ids and exact
callback URIs in `sign-in-service.toml`:

```toml
[[native]]
client-id = "symphony-ios"
redirect-uris = ["com.example.symphony:/callback"]

[[native]]
client-id = "symphony-macos"
redirect-uris = ["http://127.0.0.1:51921/callback"]
```

These are example registrations, not installed app identifiers. Each app owner supplies the
actual callback it owns. Use a claimed HTTPS app link, a reverse-domain private scheme, or an
explicit loopback IP address and port. Register loopback ports individually; there is no dynamic
port exception or wildcard. Queries, fragments, userinfo and escaped callback paths are refused.
An HTTPS app link requires the app's platform association setup. A private scheme can be claimed
by another app, so S256 and callback state verification remain mandatory. Native registrations
require an HTTPS factory origin; the callback may use HTTP only on literal loopback.

Google, GitHub or opt-in OIDC authenticates the browser to the gateway. No provider secret is
installed in either native app. The gateway is a confidential provider client and a public-client
code broker for the native apps. Provider access and ID tokens never become factory API tokens.

## Native host contract

The Swift networking adapter and Electron main process own the whole exchange. The renderer
receives connection state and API results, never a verifier, authorization code or credential.

1. Select and retain the exact HTTPS factory origin. Generate independent cryptographically
   random state and a 43–128 character RFC 7636 verifier. Retain these in the native host only,
   for this attempt. Compute the unpadded base64url SHA-256 challenge.
2. Open the system browser (iOS authentication session or desktop system browser), not an embedded
   WebView, on `ORIGIN/.sign-in/native/authorize` with these query parameters:

   | Parameter | Value |
   | --- | --- |
   | `response_type` | `code` |
   | `client_id` | registered public client id |
   | `redirect_uri` | exact registered callback |
   | `state` | random attempt state, 16–256 visible ASCII characters |
   | `code_challenge` | S256 challenge, 32 bytes encoded as base64url |
   | `code_challenge_method` | `S256` |

   The browser signs in with a configured provider and shows the app and factory origin.
   **Connect with your existing project access** confirms the connection without granting new
   access. A cross-site POST cannot confirm it. **Cancel** returns `error=access_denied`.
   Closing the browser or cancelling the platform session discards the host's pending attempt.
3. Accept only the callback for the active attempt and the registered URI. Parse each parameter
   once, compare `state` with that attempt's value and `iss` with the selected factory origin,
   and reject duplicates, unexpected callback locations or stale/cancelled attempts. A success
   contains `code`, `state`, `iss`; a cancellation contains `error`, `state`, `iss`. Only the
   one-use code travels in the callback URL. No access or refresh token travels there.
4. From the native host, POST `ORIGIN/.sign-in/native/token`, with
   `Content-Type: application/x-www-form-urlencoded` and `Origin: ORIGIN`, and these body fields:
   `grant_type=authorization_code`, `client_id`, `redirect_uri`, `code`, `code_verifier`.
   Supply no cookies, Authorization header or browser fetch metadata. Use verified HTTPS and
   disable automatic redirects on token exchanges and authenticated native requests; never send
   a factory credential to a redirect target. The response is JSON:

   ```json
   {"access_token":"OPAQUE", "token_type":"Bearer", "expires_in":43200,
    "factory":"https://factory.example"}
   ```

   Check `factory` again. Codes expire after 60 seconds and are consumed on an exchange attempt;
   the client, redirect and verifier must match. Failures return `400` with `invalid_request`.
   Duplicate or unknown input fields are refused. Token responses carry `Cache-Control: no-store`.
5. Store the bearer only in platform secure storage, keyed by the exact factory origin and
   account. Use iOS Keychain or the desktop host's OS credential adapter. Scope read caches,
   drafts and active requests separately by factory. Restarting the app may recover this bearer;
   it must not recover an unfinished browser attempt. On switching factories, cancel old requests,
   close old feeds and load only the selected factory's credential.
6. The native HTTP client supplies `Authorization: Bearer OPAQUE` and `Origin: ORIGIN` on existing
   API requests and SSE/WebSocket handshakes. Never put a token in a URL, logs, renderer storage,
   browser navigation or WebSocket subprotocol. The gateway strips bearer, cookies and any caller
   signed header before forwarding a freshly signed identity. API paths and grants are unchanged
   ([BOARD_API](../engineering/BOARD_API.md), [SIGNED_IN](SIGNED_IN.md)). A renderer remote window
   is not an authenticated native transport; the native host must mediate requests.
7. Sign out by POSTing `ORIGIN/.sign-in/native/revoke` with the same bearer and Origin. It returns
   `204`, also for an already-revoked correctly formed bearer. Delete the secure-store entry and
   close transports even if the network is unavailable; offline deletion alone cannot revoke a
   stolen bearer at the host. Revocation immediately ends native SSE and upgraded sockets. Feeds
   also end at session expiry or the signed request's five-minute deadline; reconnect while the
   session holds. A gateway restart forgets all codes and sessions. Twelve-hour expiry, `401` or
   restart requires browser sign-in again; no refresh token is issued.

Native bearers and browser cookies have separate session stores. Browser sign-out ends its
browser session; native revocation ends that native session. Provider logout or account changes
do not introspect or revoke an already-issued gateway session. An operator can restart the
gateway to invalidate all of them, and removing a board grant applies at the server immediately.
The native endpoints do not enable CORS and reject browser fetch metadata and cookies. A bad
bearer never falls back to a browser cookie or to the gateway machine's identity.

## Identity and authorization

Authentication gives no membership. Google/GitHub identities retain their existing mapping.
OIDC maps to `oidc:SHA256_ISSUER_HEX:SUBJECT_BYTES_HEX`, with lowercase hex of the exact issuer
and subject bytes. This preserves case-distinct OIDC subjects even though profile sign-ins match
ASCII case insensitively. Changing issuer transfers no grant. Read the complete mapping on
`/.sign-in/` and explicitly assign it to a profile and board powers. No email, group or provider
role grants access. An unknown identity sees no project; a known person gets only their board's
powers. A signed request from gateway loopback remains that person, never the machine owner.
Machine-only operations remain denied by the server. Hosted single-project admission is a
separate adapter boundary, with its own host policy; this contract changes none of its checks.

## Optional Auth0 or self-hosted OIDC

Either table below can accompany Google/GitHub or stand alone, but the gateway accepts only one
OIDC issuer at a time. Both are disabled by default:

```toml
[auth0]
issuer = "https://TENANT.REGION.auth0.com/"
client-id = "BROKER_CLIENT_ID"
client-secret = "BROKER_CLIENT_SECRET"
```

For a self-hosted provider, use `[oidc]` instead, for example
`issuer = "https://identity.example/realms/factory"`, with its confidential client credentials.
Register `https://factory.example/.sign-in/oidc-callback` with the provider. Enable authorization
code, S256 and `client_secret_post` for that broker client. The native app is registered with the
Symphony gateway, not with the provider; in Auth0 the gateway is a regular web application.
No Auth0 API access-token audience is needed: the ID token's audience must be the broker client
id, and the resulting opaque factory token is scoped to the gateway that issued it.

Startup fetches the issuer's `/.well-known/openid-configuration` over verified HTTPS, requiring
an exact issuer match and same-origin HTTPS authorization and token endpoints, code/S256 support
and `client_secret_post`. A discovery failure prevents listening. The gateway exchanges the
provider code with its confidential secret, verifier and exact callback, and validates issuer,
client audience/authorized party, expiry, issue time, nonce and subject. As for Google, ID tokens
are accepted only directly from that TLS token exchange, using the confidential-code-flow
exception in [OIDC Core 3.1.3.7](https://openid.net/specs/openid-connect-core-1_0.html#IDTokenValidation).
It does not accept a client-supplied provider token or use an unsigned decoded JWT as an API
credential. There is no JWKS-based bearer validator or identity provisioning platform here.

[Auth0's PKCE documentation](https://auth0.com/docs/get-started/authentication-and-authorization-flow/authorization-code-flow-with-pkce)
supports the native code flow. Its [pricing page](https://auth0.com/pricing) lists up to 25,000
external active users on the B2C free plan, 1,000 machine-to-machine authentications, and no
custom database connections or cross-app SSO on that tier. Plan and use-case entitlements must
be checked when choosing a tenant; no paid plan or tenant is provisioned by this implementation.
Auth0 operates the identity service; the factory operator still owns gateway secrets and grants.

[Keycloak's OIDC endpoints](https://www.keycloak.org/securing-apps/oidc-layers) expose realm
configuration, authorization and token endpoints for the same broker model. Self-hosting avoids
a hosted identity vendor's plan limits but makes TLS, upgrades, database backups and provider
availability the operator's responsibility. Its
[server administration guide](https://www.keycloak.org/docs/latest/server_admin/index.html)
describes configuring authorization code and PKCE. Neither option changes offline local work.

## Verification boundary

The gateway tests use disposable credentials and a local code/token fixture, with an Auth0-shaped
issuer and discovery documents. They test both native client registrations through browser login,
consent, callback and back-channel exchange, signed HTTP forwarding, invalid claims, code replay,
revocation and factory separation. Existing Google/GitHub flows and server permission guards
remain separate regression evidence. Fixture ID-token signatures and TLS/provider hosting are
simulated; the confidential exchange's claim checks and real local HTTP transport run in Rust.
No live Auth0 tenant, live Keycloak deployment, installed app callback association, Keychain or
Electron secure-storage behavior is established by these gateway tests. Native UI/device
acceptance belongs to each client task.
