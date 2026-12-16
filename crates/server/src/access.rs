//! The site signs a short-lived grant after checking the passphrase. Railway
//! knows only the public key, so direct requests must prove the same grant.
use axum::{
    extract::Request,
    http::{HeaderMap, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use ring::signature::{ED25519, UnparsedPublicKey};
use std::time::{SystemTime, UNIX_EPOCH};

const PUBLIC_KEY: &str = "7f74a8a4831da70ecc0ee1c5ecc237c2aa1013d3cbb3d9bbfecb1dbe0f26f2ae";
const COOKIE: &str = "__Host-jelly";
const TTL: u64 = 86400;

fn decode<const N: usize>(text: &str) -> Option<[u8; N]> {
    if text.len() != 2 * N || !text.is_ascii() {
        return None;
    }
    let mut out = [0; N];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}

fn authorized(headers: &HeaderMap, now: u64, key: &[u8]) -> bool {
    let mut grants = headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|h| h.to_str().ok())
        .flat_map(|line| line.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .filter_map(|(name, value)| (name == COOKIE).then_some(value));
    let Some((payload, signature)) = grants.next().and_then(|v| v.rsplit_once('.')) else {
        return false;
    };
    let Some(signature) = decode::<64>(signature) else {
        return false;
    };
    let Some((expires, nonce)) = payload
        .strip_prefix("jelly-v1.")
        .and_then(|s| s.split_once('.'))
    else {
        return false;
    };
    let Ok(expires) = expires.parse::<u64>() else {
        return false;
    };
    // Duplicate cookies are ambiguous across intermediaries. Bound future
    // timestamps as well as expired grants, even when the signature is valid.
    grants.next().is_none()
        && decode::<16>(nonce).is_some()
        && expires > now
        && expires <= now + TTL + 60
        && UnparsedPublicKey::new(&ED25519, key)
            .verify(payload.as_bytes(), &signature)
            .is_ok()
}

pub async fn protect(req: Request, next: Next) -> Response {
    // Direct cross-site sockets cannot carry the site's cookie. The upgrade
    // handler redeems a one-use, 15-second ticket issued behind this gate.
    let ticket =
        req.uri().path() == "/ws" && req.headers().contains_key(header::SEC_WEBSOCKET_PROTOCOL);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let mut response = if matches!(req.uri().path(), "/healthz" | "/readyz")
        || ticket
        || authorized(
            req.headers(),
            now,
            &decode::<32>(PUBLIC_KEY).expect("valid public key"),
        ) {
        next.run(req).await
    } else {
        (
            StatusCode::UNAUTHORIZED,
            axum::Json(serde_json::json!({"error":{"code":"private_game"}})),
        )
            .into_response()
    };
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("private, no-store"),
    );
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{Router, body::Body, routing::get};
    use ring::signature::{Ed25519KeyPair, KeyPair};
    use tower::ServiceExt;

    #[test]
    fn accepts_only_one_unexpired_signed_game_cookie() {
        let keys = Ed25519KeyPair::from_seed_unchecked(&[5; 32]).unwrap();
        let payload = "jelly-v1.3600.000102030405060708090a0b0c0d0e0f";
        let signature = keys
            .sign(payload.as_bytes())
            .as_ref()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        let grant = format!("{COOKIE}={payload}.{signature}");
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            format!("other=hello; {grant}").parse().unwrap(),
        );
        let key = keys.public_key().as_ref();
        assert!(authorized(&headers, 3500, key));
        assert!(!authorized(&headers, 3600, key));
        headers.insert(
            header::COOKIE,
            grant.replace("3600", "3700").parse().unwrap(),
        );
        assert!(!authorized(&headers, 3500, key));
        headers.insert(header::COOKIE, format!("{grant}; {grant}").parse().unwrap());
        assert!(!authorized(&headers, 3500, key));
    }

    #[tokio::test]
    async fn production_denies_unauthenticated_rooms_maps_and_socket_fallback() {
        let app = Router::new()
            .route("/healthz", get(|| async { "ok" }))
            .fallback(|| async { "sensitive" })
            .layer(axum::middleware::from_fn(protect));
        for path in [
            "/api/maps",
            "/api/session",
            "/api/rooms",
            "/api/rooms/ABCDEF",
            "/api/socket-ticket",
            "/ws",
            "/healthz",
        ] {
            let request = Request::builder().uri(path).body(Body::empty()).unwrap();
            let result = app.clone().oneshot(request).await.unwrap();
            assert_eq!(
                result.status(),
                if path == "/healthz" {
                    StatusCode::OK
                } else {
                    StatusCode::UNAUTHORIZED
                }
            );
        }
    }
}
