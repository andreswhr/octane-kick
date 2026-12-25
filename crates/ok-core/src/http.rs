// Copied from octane-twitch crates/ot-core/src/http.rs @707dd4c
//! Blocking HTTPS (ureq + rustls, statically linked: nothing from the TV's old OpenSSL).

use std::io::Read;
use std::time::Duration;

pub type Agent = ureq::Agent;

const MAX_BYTES: u64 = 16 * 1024 * 1024;

pub fn strip_query(url: &str) -> &str {
    url.split('?').next().unwrap_or(url)
}

pub fn sanitize_error(e: ureq::Error) -> anyhow::Error {
    match e {
        ureq::Error::Status(code, r) => {
            let body = r.into_string().unwrap_or_default();
            anyhow::anyhow!("HTTP {code}: {}", body.chars().take(200).collect::<String>())
        }
        ureq::Error::Transport(t) => {
            let mut msg = String::new();
            if let Some(url) = t.url() {
                msg.push_str(strip_query(&url.to_string()));
                msg.push_str(": ");
            }
            msg.push_str(&t.kind().to_string());
            if let Some(m) = t.message() {
                msg.push_str(": ");
                msg.push_str(m);
            }
            if let Some(src) = std::error::Error::source(&t) {
                msg.push_str(": ");
                msg.push_str(&src.to_string());
            }
            anyhow::anyhow!("{msg}")
        }
    }
}

pub fn agent(user_agent: &str) -> Agent {
    ureq::AgentBuilder::new()
        .user_agent(user_agent)
        .timeout_connect(Duration::from_secs(8))
        .timeout_read(Duration::from_secs(10))
        .timeout_write(Duration::from_secs(10))
        .max_idle_connections_per_host(4)
        .build()
}

pub fn get_bytes(a: &Agent, url: &str) -> anyhow::Result<Vec<u8>> {
    match a.get(url).call() {
        Ok(r) => {
            let mut v = Vec::new();
            r.into_reader().take(MAX_BYTES + 1).read_to_end(&mut v)?;
            anyhow::ensure!(v.len() as u64 <= MAX_BYTES, "response exceeds {MAX_BYTES} bytes");
            Ok(v)
        }
        Err(ureq::Error::Status(code, _)) => anyhow::bail!("HTTP {code}"),
        Err(e) => Err(sanitize_error(e)),
    }
}

pub fn get_text(a: &Agent, url: &str) -> anyhow::Result<String> {
    match a.get(url).call() {
        Ok(r) => Ok(r.into_string()?),
        Err(e) => Err(sanitize_error(e)),
    }
}

/// Fetch a signed HLS playlist. The error body of Kick's servers can echo the signed address before the reason
/// (seen on 2026-12-25), so only the reason is kept, for `gate::classify_error` and the log.
pub fn get_hls(a: &Agent, url: &str) -> anyhow::Result<String> {
    match a.get(url).call() {
        Ok(r) => Ok(r.into_string()?),
        Err(ureq::Error::Status(status, r)) => {
            let mut body = String::new();
            let _ = r.into_reader().take(64 * 1024).read_to_string(&mut body);
            anyhow::bail!("HTTP {status}: {}", hls_reason(&body));
        }
        Err(e) => Err(sanitize_error(e)),
    }
}

/// `error_code` and `error` of a playlist's refusal, each only when it is short, plain words.
fn hls_reason(body: &str) -> serde_json::Value {
    let v: serde_json::Value = serde_json::from_str(body.trim()).unwrap_or_default();
    let first = if v.is_array() { &v[0] } else { &v };
    let plain = |k: &str| {
        let s = first[k].as_str().unwrap_or_default();
        let ok = s.len() <= 64 && s.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b' '));
        if ok { s.to_string() } else { String::new() }
    };
    serde_json::json!({ "error_code": plain("error_code"), "error": plain("error") })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_query_removes_signed_params() {
        assert_eq!(strip_query("https://usher.ttvnw.net/vod/1.m3u8?nauth=SECRET&nauthsig=SIG"), "https://usher.ttvnw.net/vod/1.m3u8");
        assert_eq!(strip_query("https://usher.ttvnw.net/api/channel/hls/x.m3u8?token=SECRET&sig=SIG"), "https://usher.ttvnw.net/api/channel/hls/x.m3u8");
        assert_eq!(strip_query("https://example.com/a.m3u8"), "https://example.com/a.m3u8");
    }

    #[test]
    fn sanitize_error_hides_query_in_transport_errors() {
        let a = agent("test");
        let err = get_text(&a, "bad://usher.ttvnw.net/vod/1.m3u8?nauth=SECRET_TOK&nauthsig=SECRET_SIG").unwrap_err();
        let msg = format!("{err:#}");
        assert!(!msg.contains("SECRET_TOK"), "leaked token in: {msg}");
        assert!(!msg.contains("SECRET_SIG"), "leaked sig in: {msg}");
        assert!(!msg.contains("nauth="), "leaked query key in: {msg}");
        assert!(msg.contains("usher.ttvnw.net/vod/1.m3u8") || msg.contains("Unknown Scheme"), "unexpected msg: {msg}");
    }

    #[test]
    fn signed_hls_refusal_preserves_the_code_without_echoing_the_url() {
        use std::io::Write;
        use std::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
            let mut request = [0; 8192];
            assert!(stream.read(&mut request).unwrap() > 0);
            let body = serde_json::json!([{
                "url": format!("/vod/1.m3u8?nauth={}", "fixture_token".repeat(80)),
                "error_code": "vod_manifest_restricted",
            }]).to_string();
            write!(stream, "HTTP/1.1 403 Forbidden\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
        });
        let url = format!("http://{address}/vod/1.m3u8?nauth=fixture_token");
        let error = get_hls(&agent("test"), &url).unwrap_err();
        server.join().unwrap();
        assert_eq!(crate::gate::classify_error(&error, false), crate::gate::Failure::SubOnly);
        assert!(!error.to_string().contains("fixture_token"));
        assert!(!error.to_string().contains("nauth"));
    }

    #[test]
    fn hls_reason_keeps_plain_words_only() {
        let gone = hls_reason(r#"[{"error":"Can not find channel"}]"#).to_string();
        assert!(gone.contains("Can not find channel"));
        let odd = hls_reason(r#"[{"url":"/x.m3u8?token=SECRET","error":"bad /x.m3u8?token=SECRET","error_code":"invalid_token"}]"#).to_string();
        assert!(!odd.contains("SECRET") && odd.contains("invalid_token"));
        assert!(!hls_reason("<html>token=SECRET</html>").to_string().contains("SECRET"));
    }
}
