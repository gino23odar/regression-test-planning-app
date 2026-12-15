use std::{env, io};

use axum::{
    extract::{Request, State},
    http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, Uri, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

#[derive(Clone)]
pub struct AccessConfig {
    expected_digest: [u8; 32],
    public_origin: String,
}

impl AccessConfig {
    pub fn from_env() -> io::Result<Option<Self>> {
        let required = match env::var("TESTPILOT_AUTH_REQUIRED") {
            Ok(value) => value,
            Err(env::VarError::NotPresent) => "0".to_owned(),
            Err(_) => {
                return Err(invalid("Invalid TESTPILOT_AUTH_REQUIRED setting"));
            }
        };

        let hosted = env::var_os("RAILWAY_ENVIRONMENT_ID").is_some();

        match required.as_str() {
            "0" if hosted => {
                return Err(invalid("Authentication must be enabled on Railway"));
            }
            "0" => return Ok(None),
            "1" => {}
            _ => {
                return Err(invalid("TESTPILOT_AUTH_REQUIRED must be 0 or 1"));
            }
        }

        let username = required_setting("TESTPILOT_DEMO_USER")?;
        let password = required_setting("TESTPILOT_DEMO_PASSWORD")?;
        let origin = required_setting("TESTPILOT_PUBLIC_ORIGIN")?;

        if hosted && !origin.starts_with("https://") {
            return Err(invalid("Railway requires an HTTPS public origin"));
        }

        Self::new(&username, &password, &origin).map(Some)
    }

    pub fn new(username: &str, password: &str, origin: &str) -> io::Result<Self> {
        if username.is_empty()
            || !username
                .bytes()
                .all(|byte| byte.is_ascii_graphic() && byte != b':')
        {
            return Err(invalid("Invalid demonstration username"));
        }

        if password.len() < 24 || !password.bytes().all(|byte| byte.is_ascii_graphic()) {
            return Err(invalid(
                "Demonstration password must contain at least 24 printable ASCII characters",
            ));
        }

        validate_origin(origin)?;

        let credentials = STANDARD.encode(format!("{username}:{password}"));

        Ok(Self {
            expected_digest: Sha256::digest(credentials.as_bytes()).into(),
            public_origin: origin.to_owned(),
        })
    }

    fn authenticates(&self, headers: &HeaderMap) -> bool {
        let Some(value) =
            single_header(headers, header::AUTHORIZATION).and_then(|value| value.to_str().ok())
        else {
            return false;
        };

        let mut parts = value.split_ascii_whitespace();

        let Some(scheme) = parts.next() else {
            return false;
        };

        let Some(token) = parts.next() else {
            return false;
        };

        if !scheme.eq_ignore_ascii_case("basic") || parts.next().is_some() {
            return false;
        }

        let actual_digest: [u8; 32] = Sha256::digest(token.as_bytes()).into();

        bool::from(
            actual_digest
                .as_slice()
                .ct_eq(self.expected_digest.as_slice()),
        )
    }

    fn accepts_origin(&self, headers: &HeaderMap) -> bool {
        single_header(headers, header::ORIGIN)
            .is_some_and(|origin| origin.as_bytes() == self.public_origin.as_bytes())
    }
}

fn required_setting(name: &str) -> io::Result<String> {
    env::var(name).map_err(|_| invalid(format!("Missing or invalid {name}")))
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

fn validate_origin(origin: &str) -> io::Result<()> {
    let uri: Uri = origin
        .parse()
        .map_err(|_| invalid("Invalid TESTPILOT_PUBLIC_ORIGIN"))?;

    let scheme = uri
        .scheme_str()
        .ok_or_else(|| invalid("Public origin requires a scheme"))?;

    let authority = uri
        .authority()
        .ok_or_else(|| invalid("Public origin requires a host"))?;

    let host = authority.host();

    let loopback = matches!(host, "localhost" | "127.0.0.1");

    if scheme != "https" && !(scheme == "http" && loopback) {
        return Err(invalid(
            "Public origin requires HTTPS except for local loopback testing",
        ));
    }

    if authority.as_str().contains('@') || origin != format!("{scheme}://{authority}") {
        return Err(invalid(
            "Public origin must contain only the scheme, host and optional port",
        ));
    }

    Ok(())
}

fn single_header(headers: &HeaderMap, name: HeaderName) -> Option<&HeaderValue> {
    let all = headers.get_all(name);
    let mut values = all.iter();

    let first = values.next()?;

    if values.next().is_some() {
        return None;
    }

    Some(first)
}

fn prevent_caching(mut response: Response) -> Response {
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));

    response.headers_mut().insert(
        HeaderName::from_static("x-frame-options"),
        HeaderValue::from_static("DENY"),
    );

    response
}

fn unauthorized() -> Response {
    let mut response = (
        StatusCode::UNAUTHORIZED,
        "Valid demonstration credentials are required.",
    )
        .into_response();

    response.headers_mut().insert(
        header::WWW_AUTHENTICATE,
        HeaderValue::from_static("Basic realm=\"TestPilot\", charset=\"UTF-8\""),
    );

    prevent_caching(response)
}

pub(super) async fn authorize(
    State(config): State<AccessConfig>,
    request: Request,
    next: Next,
) -> Response {
    let read_only = request.method() == Method::GET || request.method() == Method::HEAD;

    if read_only && request.uri().path() == "/health" {
        return next.run(request).await;
    }

    if !config.authenticates(request.headers()) {
        return unauthorized();
    }

    if !read_only && !config.accepts_origin(request.headers()) {
        return prevent_caching(
            (StatusCode::FORBIDDEN, "Request origin is not permitted.").into_response(),
        );
    }

    prevent_caching(next.run(request).await)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PASSWORD: &str = "test-only-password-not-secret";

    #[test]
    fn accepts_valid_configuration() {
        assert!(AccessConfig::new("demo", PASSWORD, "https://testpilot.example",).is_ok());
    }

    #[test]
    fn accepts_loopback_http_for_local_testing() {
        assert!(AccessConfig::new("demo", PASSWORD, "http://127.0.0.1:8080",).is_ok());
    }

    #[test]
    fn rejects_invalid_credentials() {
        assert!(AccessConfig::new("", PASSWORD, "https://testpilot.example",).is_err());

        assert!(AccessConfig::new("invalid:user", PASSWORD, "https://testpilot.example",).is_err());

        assert!(AccessConfig::new("demo", "short", "https://testpilot.example",).is_err());
    }

    #[test]
    fn rejects_invalid_origins() {
        for origin in [
            "http://testpilot.example",
            "https://testpilot.example/",
            "https://testpilot.example/path",
            "https://testpilot.example?query=value",
            "https://user@testpilot.example",
            "null",
            "",
        ] {
            assert!(
                AccessConfig::new("demo", PASSWORD, origin).is_err(),
                "Unexpectedly accepted {origin}"
            );
        }
    }
}
