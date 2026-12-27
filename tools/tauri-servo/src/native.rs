//! One native winit window and Servo WebView, owned only by the event loop.

use std::cell::RefCell;
use std::io;
use std::rc::Rc;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use euclid::Scale;
use servo::{
    NavigationRequest, Preferences, RenderingContext, Servo, ServoBuilder, WebView, WebViewBuilder,
    WindowRenderingContext,
};
use servo_terminal_embed_probe::input::InputState;
use tauri_runtime::webview::{
    DocumentTitleChangedHandler, NavigationHandler, OnPageLoadHandler, PageLoadEvent,
    PendingWebview,
};
use tauri_runtime::window::PendingWindow;
use tauri_runtime::{Error, UserEvent};
use tracing::warn;
use url::Url;
use winit::event_loop::ActiveEventLoop;
use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use winit::window::Window;

use crate::ServoRuntime;
use crate::state::{LoopMessage, Shared, WindowSnapshot, unsupported_webview};

pub(crate) struct Native {
    // The view's delegate holds an Rc<Native>. Close must take the view first
    // to break the cycle and retain the surface until Servo has stopped.
    pub(crate) webview: RefCell<Option<WebView>>,
    pub(crate) servo: Servo,
    pub(crate) rendering_context: Rc<WindowRenderingContext>,
    pub(crate) window: Window,
    pub(crate) label: String,
    pub(crate) allowed_origin: url::Origin,
    pub(crate) input: InputState,
    pub(crate) snapshot: Arc<Mutex<WindowSnapshot>>,
    navigation_handler: Option<Box<NavigationHandler>>,
    on_page_load_handler: Option<Box<OnPageLoadHandler>>,
    title_changed_handler: Option<Box<DocumentTitleChangedHandler>>,
}

#[derive(Clone)]
struct Waker<T: UserEvent>(Arc<Shared<T>>);

impl<T: UserEvent> embedder_traits::EventLoopWaker for Waker<T> {
    fn clone_box(&self) -> Box<dyn embedder_traits::EventLoopWaker> {
        Box::new(self.clone())
    }

    fn wake(&self) {
        if self.0.wake_pending.swap(true, Ordering::AcqRel) {
            return;
        }
        if let Err(error) = self.0.send(LoopMessage::Wake) {
            self.0.wake_pending.store(false, Ordering::Release);
            warn!(?error, "Failed to wake Servo event loop");
        }
    }
}

impl Native {
    pub(crate) fn start<T: UserEvent>(
        active: &ActiveEventLoop,
        shared: &Arc<Shared<T>>,
        mut pending: PendingWindow<T, ServoRuntime<T>>,
    ) -> tauri_runtime::Result<Rc<Self>> {
        let mut webview = pending
            .webview
            .take()
            .ok_or_else(|| unsupported_webview("window without a WebView"))?;
        let url =
            Url::parse(&webview.url).map_err(|error| Error::CreateWebview(Box::new(error)))?;
        validate_loopback(&url)?;
        if let Some(feature) = unsupported_feature(&webview) {
            return Err(unsupported_webview(feature));
        }

        if !webview.uri_scheme_protocols.is_empty() || webview.ipc_handler.is_some() {
            warn!("Tauri custom protocols and IPC are unavailable in the Servo experiment");
        }
        if !webview.webview_attributes.initialization_scripts.is_empty() {
            warn!("Tauri initialization scripts are unavailable in the Servo experiment");
        }

        let attributes = pending.window_builder.into_attributes()?;
        let display = active.display_handle().map_err(window_error)?;
        let window = active.create_window(attributes).map_err(window_error)?;
        let handle = window.window_handle().map_err(window_error)?;
        let context = Rc::new(
            WindowRenderingContext::new(display, handle, window.inner_size())
                .map_err(|error| window_error(format!("Surface creation: {error:?}")))?,
        );
        context
            .make_current()
            .map_err(|error| window_error(format!("Surface binding: {error:?}")))?;

        let mut preferences = Preferences::default();
        preferences.dom_webgl2_enabled = true;
        preferences.dom_intersection_observer_enabled = true;
        let servo = ServoBuilder::default()
            .preferences(preferences)
            .event_loop_waker(Box::new(Waker(shared.clone())))
            .build();
        servo.setup_logging();
        let state = Rc::new(Self {
            webview: RefCell::new(None),
            servo,
            rendering_context: context,
            window,
            label: pending.label,
            allowed_origin: url.origin(),
            input: InputState::default(),
            snapshot: shared.snapshot.clone(),
            navigation_handler: webview.navigation_handler.take(),
            on_page_load_handler: webview.on_page_load_handler.take(),
            title_changed_handler: webview.document_title_changed_handler.take(),
        });
        let webview = WebViewBuilder::new(&state.servo, state.rendering_context.clone())
            .url(url)
            .hidpi_scale_factor(Scale::new(state.window.scale_factor() as f32))
            .delegate(state.clone())
            .build();
        webview.set_focused(true);
        *state.webview.borrow_mut() = Some(webview);
        state.servo.spin_event_loop();
        state.window.request_redraw();
        Ok(state)
    }

    pub(crate) fn close(&self) {
        self.webview.borrow_mut().take();
        self.servo.spin_event_loop();
    }
}

impl servo::WebViewDelegate for Native {
    fn notify_new_frame_ready(&self, _: WebView) {
        self.window.request_redraw();
    }

    fn show_console_message(
        &self,
        _: WebView,
        _: embedder_traits::ConsoleLogLevel,
        message: String,
    ) {
        if let Some(renderer) = fixture_renderer_label(&message) {
            eprintln!("fixture renderer {renderer}");
        }
    }

    fn request_navigation(&self, _: WebView, request: NavigationRequest) {
        let is_allowed_by_app = self
            .navigation_handler
            .as_ref()
            .is_none_or(|handler| handler(&request.url));
        let is_allowed_origin = servo_terminal_embed_probe::is_fixture_url(&request.url)
            && request.url.origin() == self.allowed_origin;
        if is_allowed_origin && is_allowed_by_app {
            request.allow();
        } else {
            warn!(url = %request.url, "Denied navigation outside fixture origin");
            request.deny();
        }
    }

    fn notify_url_changed(&self, _: WebView, url: Url) {
        self.snapshot.lock().unwrap().url = url.to_string();
    }

    fn notify_page_title_changed(&self, _: WebView, title: Option<String>) {
        if let (Some(handler), Some(title)) = (&self.title_changed_handler, title) {
            handler(title);
        }
    }

    fn notify_load_status_changed(&self, webview: WebView, status: embedder_traits::LoadStatus) {
        let event = match status {
            embedder_traits::LoadStatus::Started => PageLoadEvent::Started,
            embedder_traits::LoadStatus::Complete => PageLoadEvent::Finished,
            _ => return,
        };
        if let (Some(handler), Some(url)) = (&self.on_page_load_handler, webview.url()) {
            handler(url, event);
        }
    }
}

fn fixture_renderer_label(message: &str) -> Option<&'static str> {
    match message.strip_prefix("Terminal fixture ")? {
        "A DOM" => Some("A dom"),
        "B DOM" => Some("B dom"),
        "A WebGL" => Some("A webgl"),
        "B WebGL" => Some("B webgl"),
        "A DOM (WebGL unavailable)" => Some("A dom-fallback"),
        "B DOM (WebGL unavailable)" => Some("B dom-fallback"),
        _ => None,
    }
}

// Tauri fills in this path even when the caller requested no persistent
// profile. Servo does not use the path. Reject custom profile requests.
fn custom_directory(path: &std::path::Path) -> bool {
    dirs::data_local_dir()
        .is_none_or(|root| path != root.join("net.leynos.velocetty.servo-experiment"))
}

fn unsupported_feature<T: UserEvent>(
    webview: &PendingWebview<T, ServoRuntime<T>>,
) -> Option<&'static str> {
    let attrs = &webview.webview_attributes;
    [
        ("new-window callback", webview.new_window_handler.is_some()),
        (
            "resource interception",
            webview.web_resource_request_handler.is_some(),
        ),
        ("download callback", webview.download_handler.is_some()),
        (
            "permission callback",
            webview.permission_request_handler.is_some(),
        ),
        (
            "process termination callback",
            webview.on_web_content_process_terminate_handler.is_some(),
        ),
        ("JavaScript disabled", attrs.javascript_disabled),
        ("proxy URL", attrs.proxy_url.is_some()),
        (
            "browser extensions",
            attrs.browser_extensions_enabled || attrs.extensions_path.is_some(),
        ),
        (
            "data directory",
            attrs
                .data_directory
                .as_deref()
                .is_some_and(custom_directory),
        ),
        ("incognito", attrs.incognito),
        ("transparent WebView", attrs.transparent),
        ("custom user agent", attrs.user_agent.is_some()),
    ]
    .into_iter()
    .find_map(|(feature, requested)| requested.then_some(feature))
}

pub(crate) fn validate_loopback(url: &Url) -> tauri_runtime::Result<()> {
    if servo_terminal_embed_probe::is_fixture_url(url) {
        Ok(())
    } else {
        Err(unsupported_webview("non-loopback origin"))
    }
}

fn window_error(error: impl std::fmt::Display) -> Error {
    Error::CreateWindow(Box::new(io::Error::other(error.to_string())))
}

#[cfg(test)]
mod tests {
    use super::{fixture_renderer_label, validate_loopback};
    use url::Url;

    #[test]
    fn rejects_non_loopback_origins() {
        for candidate in [
            "https://127.0.0.1:8000",
            "http://localhost:8000",
            "http://127.0.0.1",
        ] {
            assert!(validate_loopback(&Url::parse(candidate).unwrap()).is_err());
        }
        assert!(validate_loopback(&Url::parse("http://127.0.0.1:8000").unwrap()).is_ok());
    }

    #[test]
    fn permits_only_the_implicit_tauri_profile() {
        let root = dirs::data_local_dir().unwrap();
        assert!(!super::custom_directory(
            &root.join("net.leynos.velocetty.servo-experiment")
        ));
        assert!(super::custom_directory(&root.join("another-profile")));
    }

    #[test]
    fn renderer_label_ignores_page_text_and_reports_only_known_states() {
        assert_eq!(
            fixture_renderer_label("Terminal fixture A DOM"),
            Some("A dom")
        );
        assert_eq!(
            fixture_renderer_label("Terminal fixture B WebGL"),
            Some("B webgl")
        );
        assert_eq!(
            fixture_renderer_label("Terminal fixture A DOM (WebGL unavailable)"),
            Some("A dom-fallback")
        );
        assert_eq!(fixture_renderer_label("Other page WebGL"), None);
    }
}
