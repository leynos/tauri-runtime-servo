//! Tauri's runtime entry point for the pinned Servo event loop.

use std::sync::atomic::{AtomicBool, AtomicUsize};
use std::sync::{Arc, Mutex};
use winit::event_loop::ControlFlow;
use winit::event_loop::EventLoop;

use crate::runner::Runner;
use crate::state::{LoopMessage, Shared, create_window, unsupported_webview, unsupported_window};

use crate::*;
use tauri_runtime::dpi::*;
use tauri_runtime::monitor::*;
use tauri_runtime::webview::*;
use tauri_runtime::window::*;
use tauri_runtime::*;
use tauri_utils::Theme;

impl<T: UserEvent> Runtime<T> for ServoRuntime<T> {
    type WindowDispatcher = ServoWindowDispatch<T>;
    type WebviewDispatcher = ServoWebviewDispatch<T>;
    type Handle = ServoHandle<T>;
    type EventLoopProxy = ServoProxy<T>;
    type RuntimeWebviewAttributes = ();
    type Webview = ();
    type RuntimeInitAttrs = ServoAttrs;
    type WindowOpener = ();
    fn new(args: RuntimeInitArgs<Self::RuntimeInitAttrs>) -> Result<Self> {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        if !args.custom_schemes.is_empty() {
            tracing::warn!("Tauri custom schemes are unavailable in the Servo experiment");
        }
        let loop_: EventLoop<LoopMessage<T>> = EventLoop::with_user_event()
            .build()
            .map_err(|error| Error::CreateWindow(Box::new(error)))?;
        loop_.set_control_flow(ControlFlow::Wait);
        let shared = Arc::new(Shared {
            proxy: loop_.create_proxy(),
            has_window: AtomicBool::new(false),
            wake_pending: AtomicBool::new(false),
            pending_commands: AtomicUsize::new(0),
            snapshot: Arc::new(Mutex::new(Default::default())),
        });
        Ok(Self { loop_, shared })
    }

    #[cfg(any(
        windows,
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    fn new_any_thread(_args: RuntimeInitArgs<Self::RuntimeInitAttrs>) -> Result<Self> {
        Err(unsupported_window("initialize outside the main thread"))
    }

    fn create_proxy(&self) -> Self::EventLoopProxy {
        ServoProxy {
            shared: self.shared.clone(),
        }
    }

    fn handle(&self) -> Self::Handle {
        ServoHandle {
            shared: self.shared.clone(),
        }
    }

    fn create_window<F: Fn(RawWindow) + Send + 'static>(
        &self,
        pending: PendingWindow<T, Self>,
        after_window_creation: Option<F>,
    ) -> Result<DetachedWindow<T, Self>> {
        create_window(&self.shared, pending, after_window_creation)
    }

    fn create_webview(
        &self,
        _window_id: WindowId,
        _pending: PendingWebview<T, Self>,
    ) -> Result<DetachedWebview<T, Self>> {
        Err(unsupported_webview("create a child WebView"))
    }

    fn primary_monitor(&self) -> Option<Monitor> {
        None
    }

    fn monitor_from_point(&self, _x: f64, _y: f64) -> Option<Monitor> {
        None
    }

    fn available_monitors(&self) -> Vec<Monitor> {
        Vec::new()
    }

    fn cursor_position(&self) -> Result<PhysicalPosition<f64>> {
        Err(unsupported_window("cursor_position"))
    }

    fn set_theme(&self, theme: Option<Theme>) {
        if theme.is_some() {
            tracing::warn!("Tauri theme override is unavailable in the Servo experiment");
        }
    }

    #[cfg(target_os = "macos")]
    fn set_activation_policy(&mut self, activation_policy: ActivationPolicy) {
        todo!()
    }

    #[cfg(target_os = "macos")]
    fn set_activate_ignoring_other_apps(&mut self, ignore: bool) {
        todo!()
    }

    #[cfg(target_os = "macos")]
    fn set_dock_visibility(&mut self, visible: bool) {
        todo!()
    }

    #[cfg(target_os = "macos")]
    fn show(&self) {
        todo!()
    }

    #[cfg(target_os = "macos")]
    fn hide(&self) {
        todo!()
    }

    fn set_device_event_filter(&mut self, filter: DeviceEventFilter) {
        tracing::debug!(
            ?filter,
            "Raw device-event filtering is unavailable on Linux"
        );
    }

    fn run_iteration<F: FnMut(RunEvent<T>) + 'static>(&mut self, _callback: F) {
        panic!("Servo runtime does not support run_iteration; use run_return");
    }

    fn run_return<F: FnMut(RunEvent<T>) + 'static>(self, callback: F) -> i32 {
        let mut runner = Runner::new(self.shared, callback);
        if let Err(error) = self.loop_.run_app(&mut runner) {
            tracing::error!(?error, "Servo event loop failed");
            return 1;
        }
        runner.exit_code()
    }

    fn run<F: FnMut(RunEvent<T>) + 'static>(self, callback: F) {
        let _ = self.run_return(callback);
    }
}
