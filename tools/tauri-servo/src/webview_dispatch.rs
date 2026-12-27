//! Tauri WebView operations exposed by the one-window Servo experiment.

use crate::state::{LoopMessage, unsupported_webview};

use crate::*;
use tauri_runtime::dpi::*;
use tauri_runtime::window::*;
use tauri_runtime::*;
use tauri_utils::config::Color;
use url::Url;

impl<T: UserEvent> WebviewDispatch<T> for ServoWebviewDispatch<T> {
    type Runtime = ServoRuntime<T>;
    fn run_on_main_thread<F: FnOnce() + Send + 'static>(&self, f: F) -> Result<()> {
        self.shared.run_task(f)
    }

    fn with_webview<F: FnOnce(<Self::Runtime as Runtime<T>>::Webview) + Send + 'static>(
        &self,
        _f: F,
    ) -> Result<()> {
        Err(crate::state::unsupported_webview("with_webview"))
    }

    #[cfg(target_os = "ios")]
    fn with_ios_webview<F: FnOnce(webview::IosWebviewHandle) + Send + 'static>(
        &self,
        f: F,
    ) -> Result<()> {
        Err(crate::state::unsupported_webview("with_ios_webview"))
    }

    fn open_devtools(&self) {
        tracing::warn!("Servo runtime does not support open_devtools")
    }

    fn close_devtools(&self) {
        tracing::warn!("Servo runtime does not support close_devtools")
    }

    fn is_devtools_open(&self) -> Result<bool> {
        Err(crate::state::unsupported_webview("is_devtools_open"))
    }

    fn url(&self) -> Result<String> {
        Ok(self.shared.snapshot.lock().unwrap().url.clone())
    }

    fn bounds(&self) -> Result<Rect> {
        let size = self.shared.snapshot.lock().unwrap().size;
        Ok(Rect {
            position: Position::Physical(PhysicalPosition::new(0, 0)),
            size: Size::Physical(size),
        })
    }

    fn position(&self) -> Result<PhysicalPosition<i32>> {
        Ok(PhysicalPosition::new(0, 0))
    }

    fn size(&self) -> Result<PhysicalSize<u32>> {
        Ok(self.shared.snapshot.lock().unwrap().size)
    }

    fn navigate(&self, url: Url) -> Result<()> {
        let current = Url::parse(&self.shared.snapshot.lock().unwrap().url)
            .map_err(|error| Error::CreateWebview(Box::new(error)))?;
        if !servo_terminal_embed_probe::is_fixture_url(&url) || url.origin() != current.origin() {
            return Err(unsupported_webview("cross-origin navigation"));
        }
        self.shared.send(LoopMessage::Navigate(url))
    }

    fn reload(&self) -> Result<()> {
        self.shared.send(LoopMessage::Reload)
    }

    fn go_back(&self) -> Result<()> {
        Err(crate::state::unsupported_webview("go_back"))
    }

    fn can_go_back(&self) -> Result<bool> {
        Err(crate::state::unsupported_webview("can_go_back"))
    }

    fn go_forward(&self) -> Result<()> {
        Err(crate::state::unsupported_webview("go_forward"))
    }

    fn can_go_forward(&self) -> Result<bool> {
        Err(crate::state::unsupported_webview("can_go_forward"))
    }

    fn print(&self) -> Result<()> {
        Err(crate::state::unsupported_webview("print"))
    }

    fn close(&self) -> Result<()> {
        self.shared.send(LoopMessage::Close)
    }

    fn set_bounds(&self, _bounds: Rect) -> Result<()> {
        Err(crate::state::unsupported_webview("set_bounds"))
    }

    fn set_size(&self, _size: Size) -> Result<()> {
        Err(crate::state::unsupported_webview("set_size"))
    }

    fn set_position(&self, _position: Position) -> Result<()> {
        Err(crate::state::unsupported_webview("set_position"))
    }

    fn set_focus(&self) -> Result<()> {
        self.shared.send(LoopMessage::SetFocus)
    }

    fn hide(&self) -> Result<()> {
        Err(crate::state::unsupported_webview("hide"))
    }

    fn show(&self) -> Result<()> {
        Err(crate::state::unsupported_webview("show"))
    }

    fn eval_script<S: Into<String>>(&self, _script: S) -> Result<()> {
        Err(unsupported_webview("eval_script without document identity"))
    }

    fn eval_script_with_callback<S: Into<String>>(
        &self,
        _script: S,
        _callback: impl Fn(String) + Send + 'static,
    ) -> Result<()> {
        Err(crate::state::unsupported_webview(
            "eval_script_with_callback",
        ))
    }

    fn reparent(&self, _window_id: WindowId) -> Result<()> {
        Err(crate::state::unsupported_webview("reparent"))
    }

    fn cookies_for_url(&self, _url: Url) -> Result<Vec<Cookie<'static>>> {
        Err(crate::state::unsupported_webview("cookies_for_url"))
    }

    fn cookies(&self) -> Result<Vec<Cookie<'static>>> {
        Err(crate::state::unsupported_webview("cookies"))
    }

    fn set_cookie(&self, _cookie: Cookie<'_>) -> Result<()> {
        Err(crate::state::unsupported_webview("set_cookie"))
    }

    fn delete_cookie(&self, _cookie: Cookie<'_>) -> Result<()> {
        Err(crate::state::unsupported_webview("delete_cookie"))
    }

    fn set_auto_resize(&self, _auto_resize: bool) -> Result<()> {
        Err(crate::state::unsupported_webview("set_auto_resize"))
    }

    fn set_zoom(&self, _scale_factor: f64) -> Result<()> {
        Err(crate::state::unsupported_webview("set_zoom"))
    }

    fn set_background_color(&self, _color: Option<Color>) -> Result<()> {
        Err(crate::state::unsupported_webview("set_background_color"))
    }

    fn clear_all_browsing_data(&self) -> Result<()> {
        Err(crate::state::unsupported_webview("clear_all_browsing_data"))
    }
}
