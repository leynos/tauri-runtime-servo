//! Thread-safe Tauri handle that forwards work to the Servo event loop.

use crate::state::{LoopMessage, create_window, unsupported_webview};
use winit::raw_window_handle::{self, DisplayHandle};

use crate::*;
use tauri_runtime::dpi::*;
use tauri_runtime::monitor::*;
use tauri_runtime::webview::*;
use tauri_runtime::window::*;
use tauri_runtime::*;
use tauri_utils::Theme;

impl<T: UserEvent> RuntimeHandle<T> for ServoHandle<T> {
    type Runtime = ServoRuntime<T>;
    fn create_proxy(&self) -> <Self::Runtime as Runtime<T>>::EventLoopProxy {
        ServoProxy {
            shared: self.shared.clone(),
        }
    }

    #[cfg(target_os = "macos")]
    fn set_activation_policy(&self, activation_policy: ActivationPolicy) -> Result<()> {
        Err(crate::state::unsupported_window("set_activation_policy"))
    }

    #[cfg(target_os = "macos")]
    fn set_dock_visibility(&self, visible: bool) -> Result<()> {
        Err(crate::state::unsupported_window("set_dock_visibility"))
    }

    fn request_exit(&self, code: i32) -> Result<()> {
        self.shared.send(LoopMessage::Exit(code))
    }

    fn create_window<F: Fn(RawWindow) + Send + 'static>(
        &self,
        pending: PendingWindow<T, Self::Runtime>,
        after_window_creation: Option<F>,
    ) -> Result<DetachedWindow<T, Self::Runtime>> {
        create_window(&self.shared, pending, after_window_creation)
    }

    fn create_webview(
        &self,
        _window_id: WindowId,
        _pending: PendingWebview<T, Self::Runtime>,
    ) -> Result<DetachedWebview<T, Self::Runtime>> {
        Err(unsupported_webview("create a child WebView"))
    }

    fn run_on_main_thread<F: FnOnce() + Send + 'static>(&self, f: F) -> Result<()> {
        self.shared.run_task(f)
    }

    fn display_handle(
        &self,
    ) -> std::result::Result<DisplayHandle<'_>, raw_window_handle::HandleError> {
        Err(winit::raw_window_handle::HandleError::Unavailable)
    }

    fn primary_monitor(&self) -> Result<Option<Monitor>> {
        Err(crate::state::unsupported_window("primary_monitor"))
    }

    fn monitor_from_point(&self, _x: f64, _y: f64) -> Result<Option<Monitor>> {
        Err(crate::state::unsupported_window("monitor_from_point"))
    }

    fn available_monitors(&self) -> Result<Vec<Monitor>> {
        Err(crate::state::unsupported_window("available_monitors"))
    }

    fn cursor_position(&self) -> Result<PhysicalPosition<f64>> {
        Err(crate::state::unsupported_window("cursor_position"))
    }

    fn set_theme(&self, theme: Option<Theme>) {
        if theme.is_some() {
            tracing::warn!("Tauri theme override is unavailable in the Servo experiment");
        }
    }

    #[cfg(target_os = "macos")]
    fn show(&self) -> Result<()> {
        Err(crate::state::unsupported_window("show"))
    }

    #[cfg(target_os = "macos")]
    fn hide(&self) -> Result<()> {
        Err(crate::state::unsupported_window("hide"))
    }

    fn set_device_event_filter(&self, _filter: DeviceEventFilter) {
        tracing::warn!("Servo runtime does not support set_device_event_filter")
    }

    fn custom_scheme_url(&self, scheme: &str, _https: bool) -> String {
        format!("{scheme}://localhost")
    }

    fn webview_version(&self) -> Result<String> {
        Ok(String::from("Servo fork a958feef"))
    }

    #[cfg(target_os = "android")]
    fn find_class<'a>(
        &self,
        env: &mut jni::JNIEnv<'a>,
        activity: &jni::objects::JObject<'_>,
        name: impl Into<String>,
    ) -> std::result::Result<jni::objects::JClass<'a>, jni::errors::Error> {
        panic!("Servo runtime does not support find_class")
    }

    #[cfg(target_os = "android")]
    fn run_on_android_context<F>(&self, f: F)
    where
        F: FnOnce(&mut jni::JNIEnv, &jni::objects::JObject, &jni::objects::JObject)
            + Send
            + 'static,
    {
        tracing::warn!("Servo runtime does not support run_on_android_context")
    }

    #[cfg(any(target_os = "macos", target_os = "ios"))]
    fn fetch_data_store_identifiers<F: FnOnce(Vec<[u8; 16]>) + Send + 'static>(
        &self,
        cb: F,
    ) -> Result<()> {
        Err(crate::state::unsupported_window(
            "fetch_data_store_identifiers",
        ))
    }

    #[cfg(any(target_os = "macos", target_os = "ios"))]
    fn remove_data_store<F: FnOnce(Result<()>) + Send + 'static>(
        &self,
        uuid: [u8; 16],
        cb: F,
    ) -> Result<()> {
        Err(crate::state::unsupported_window("remove_data_store"))
    }
}
