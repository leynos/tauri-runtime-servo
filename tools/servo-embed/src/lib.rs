//! Input adapter shared by the native probe and the experimental runtime.

pub mod input;

/// Accept only an HTTP fixture on the IPv4 loopback address with an explicit port.
///
/// Example: an ephemeral local server is allowed, while a remote host is not.
///
/// ```
/// use servo_terminal_embed_probe::is_fixture_url;
/// use url::Url;
///
/// # fn main() -> Result<(), url::ParseError> {
/// let local = Url::parse("http://127.0.0.1:8765/index.html")?;
/// let remote = Url::parse("http://example.org:8765/index.html")?;
/// assert!(is_fixture_url(&local));
/// assert!(!is_fixture_url(&remote));
/// # Ok(())
/// # }
/// ```
pub fn is_fixture_url(url: &url::Url) -> bool {
    if url.scheme() != "http" {
        return false;
    }
    if url.host_str() != Some("127.0.0.1") {
        return false;
    }
    if url.port().is_none() {
        return false;
    }
    if !url.username().is_empty() {
        return false;
    }
    url.password().is_none()
}
