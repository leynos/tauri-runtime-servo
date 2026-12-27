//! Experimental Tauri 3 runtime backed by the pinned Servo fork.

#[cfg(not(target_os = "linux"))]
compile_error!("The Servo Tauri experiment currently supports Linux/X11 only");

use tauri_runtime::UserEvent;

mod handle;
mod native;
mod runner;
mod runtime;
mod state;
mod webview_dispatch;
mod window_builder;
mod window_dispatch;

pub const TAURI_WORKSPACE_REVISION: &str = "81bfb7ca8f1a17be1e48c9b0d167c77b2137f9d3";

#[derive(Debug, Default)]
pub struct ServoAttrs;

impl<T: UserEvent> tauri_runtime::RuntimeInitAttrs<T> for ServoAttrs {
    type Runtime = ServoRuntime<T>;
}

pub use state::{ServoHandle, ServoProxy, ServoRuntime, ServoWebviewDispatch, ServoWindowDispatch};
pub use window_builder::ServoWindowBuilder;

/// Parse a URL for the controlled loopback service used by this experiment.
///
/// `parse_loopback_url("http://127.0.0.1:8765/")` succeeds. A remote origin,
/// a hostname alias, or an implicit port is rejected.
pub fn parse_loopback_url(raw: &str) -> tauri_runtime::Result<url::Url> {
    let url = url::Url::parse(raw)
        .map_err(|error| tauri_runtime::Error::CreateWebview(Box::new(error)))?;
    native::validate_loopback(&url)?;
    Ok(url)
}

#[test]
fn pinned_revision_is_forty_hex_digits() {
    assert_eq!(TAURI_WORKSPACE_REVISION.len(), 40);
    assert!(
        TAURI_WORKSPACE_REVISION
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit())
    );
}
