//! Tauri window operations backed by one native winit window.

use crate::state::{LoopMessage, create_window};
use winit::raw_window_handle;

use crate::*;
use tauri_runtime::dpi::*;
use tauri_runtime::monitor::*;
use tauri_runtime::webview::*;
use tauri_runtime::window::*;
use tauri_runtime::*;
use tauri_utils::Theme;
use tauri_utils::config::Color;

impl<T: UserEvent> WindowDispatch<T> for ServoWindowDispatch<T> {
    type Runtime = ServoRuntime<T>;
    type WindowBuilder = ServoWindowBuilder;
    fn run_on_main_thread<F: FnOnce() + Send + 'static>(&self, f: F) -> Result<()> {
        self.shared.run_task(f)
    }

    fn scale_factor(&self) -> Result<f64> {
        Ok(self.shared.snapshot.lock().unwrap().scale_factor)
    }

    fn inner_position(&self) -> Result<PhysicalPosition<i32>> {
        Err(crate::state::unsupported_window("inner_position"))
    }

    fn outer_position(&self) -> Result<PhysicalPosition<i32>> {
        Err(crate::state::unsupported_window("outer_position"))
    }

    fn inner_size(&self) -> Result<PhysicalSize<u32>> {
        Ok(self.shared.snapshot.lock().unwrap().size)
    }

    fn outer_size(&self) -> Result<PhysicalSize<u32>> {
        Err(crate::state::unsupported_window("outer_size"))
    }

    fn is_fullscreen(&self) -> Result<bool> {
        Err(crate::state::unsupported_window("is_fullscreen"))
    }

    fn is_minimized(&self) -> Result<bool> {
        Ok(self.shared.snapshot.lock().unwrap().minimized)
    }

    fn is_maximized(&self) -> Result<bool> {
        Err(crate::state::unsupported_window("is_maximized"))
    }

    fn is_focused(&self) -> Result<bool> {
        Ok(self.shared.snapshot.lock().unwrap().focused)
    }

    fn is_decorated(&self) -> Result<bool> {
        Err(crate::state::unsupported_window("is_decorated"))
    }

    fn is_resizable(&self) -> Result<bool> {
        Err(crate::state::unsupported_window("is_resizable"))
    }

    fn is_maximizable(&self) -> Result<bool> {
        Err(crate::state::unsupported_window("is_maximizable"))
    }

    fn is_minimizable(&self) -> Result<bool> {
        Err(crate::state::unsupported_window("is_minimizable"))
    }

    fn is_closable(&self) -> Result<bool> {
        Err(crate::state::unsupported_window("is_closable"))
    }

    fn is_visible(&self) -> Result<bool> {
        Ok(self.shared.snapshot.lock().unwrap().visible)
    }

    fn is_enabled(&self) -> Result<bool> {
        Err(crate::state::unsupported_window("is_enabled"))
    }

    fn is_always_on_top(&self) -> Result<bool> {
        Err(crate::state::unsupported_window("is_always_on_top"))
    }

    fn title(&self) -> Result<String> {
        Ok(self.shared.snapshot.lock().unwrap().title.clone())
    }

    fn current_monitor(&self) -> Result<Option<Monitor>> {
        Err(crate::state::unsupported_window("current_monitor"))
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

    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    fn gtk_window(&self) -> Result<*mut std::ffi::c_void> {
        Err(crate::state::unsupported_window("gtk_window"))
    }

    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    fn default_vbox(&self) -> Result<*mut std::ffi::c_void> {
        Err(crate::state::unsupported_window("default_vbox"))
    }

    #[cfg(target_os = "android")]
    fn activity_name(&self) -> Result<String> {
        Err(crate::state::unsupported_window("activity_name"))
    }

    #[cfg(target_os = "ios")]
    fn scene_identifier(&self) -> Result<String> {
        Err(crate::state::unsupported_window("scene_identifier"))
    }

    fn window_handle(
        &self,
    ) -> std::result::Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError>
    {
        Err(winit::raw_window_handle::HandleError::Unavailable)
    }

    fn theme(&self) -> Result<Theme> {
        Err(crate::state::unsupported_window("theme"))
    }

    fn center(&self) -> Result<()> {
        Err(crate::state::unsupported_window("center"))
    }

    fn request_user_attention(&self, _request_type: Option<UserAttentionType>) -> Result<()> {
        Err(crate::state::unsupported_window("request_user_attention"))
    }

    fn create_window<F: Fn(RawWindow) + Send + 'static>(
        &mut self,
        pending: PendingWindow<T, Self::Runtime>,
        after_window_creation: Option<F>,
    ) -> Result<DetachedWindow<T, Self::Runtime>> {
        create_window(&self.shared, pending, after_window_creation)
    }

    fn create_webview(
        &mut self,
        _pending: PendingWebview<T, Self::Runtime>,
    ) -> Result<DetachedWebview<T, Self::Runtime>> {
        Err(crate::state::unsupported_window("create_webview"))
    }

    fn set_resizable(&self, _resizable: bool) -> Result<()> {
        Err(crate::state::unsupported_window("set_resizable"))
    }

    fn set_enabled(&self, _enabled: bool) -> Result<()> {
        Err(crate::state::unsupported_window("set_enabled"))
    }

    fn set_maximizable(&self, _maximizable: bool) -> Result<()> {
        Err(crate::state::unsupported_window("set_maximizable"))
    }

    fn set_minimizable(&self, _minimizable: bool) -> Result<()> {
        Err(crate::state::unsupported_window("set_minimizable"))
    }

    fn set_closable(&self, _closable: bool) -> Result<()> {
        Err(crate::state::unsupported_window("set_closable"))
    }

    fn set_title<S: Into<String>>(&self, title: S) -> Result<()> {
        let title = title.into();
        self.shared.send(LoopMessage::SetTitle(title.clone()))?;
        self.shared.snapshot.lock().unwrap().title = title;
        Ok(())
    }

    fn maximize(&self) -> Result<()> {
        Err(crate::state::unsupported_window("maximize"))
    }

    fn unmaximize(&self) -> Result<()> {
        Err(crate::state::unsupported_window("unmaximize"))
    }

    fn minimize(&self) -> Result<()> {
        self.shared.send(LoopMessage::SetMinimized(true))
    }

    fn unminimize(&self) -> Result<()> {
        self.shared.send(LoopMessage::SetMinimized(false))
    }

    fn show(&self) -> Result<()> {
        self.shared.send(LoopMessage::SetVisible(true))
    }

    fn hide(&self) -> Result<()> {
        self.shared.send(LoopMessage::SetVisible(false))
    }

    fn close(&self) -> Result<()> {
        self.shared.send(LoopMessage::Close)
    }

    fn destroy(&self) -> Result<()> {
        self.shared.send(LoopMessage::Close)
    }

    fn set_decorations(&self, _decorations: bool) -> Result<()> {
        Err(crate::state::unsupported_window("set_decorations"))
    }

    fn set_shadow(&self, _enable: bool) -> Result<()> {
        Err(crate::state::unsupported_window("set_shadow"))
    }

    fn set_always_on_bottom(&self, _always_on_bottom: bool) -> Result<()> {
        Err(crate::state::unsupported_window("set_always_on_bottom"))
    }

    fn set_always_on_top(&self, _always_on_top: bool) -> Result<()> {
        Err(crate::state::unsupported_window("set_always_on_top"))
    }

    fn set_visible_on_all_workspaces(&self, _visible_on_all_workspaces: bool) -> Result<()> {
        Err(crate::state::unsupported_window(
            "set_visible_on_all_workspaces",
        ))
    }

    fn set_background_color(&self, _color: Option<Color>) -> Result<()> {
        Err(crate::state::unsupported_window("set_background_color"))
    }

    fn set_content_protected(&self, _protected: bool) -> Result<()> {
        Err(crate::state::unsupported_window("set_content_protected"))
    }

    fn set_size(&self, size: Size) -> Result<()> {
        let scale = self.shared.snapshot.lock().unwrap().scale_factor;
        self.shared
            .send(LoopMessage::SetSize(size.to_physical(scale)))
    }

    fn set_min_size(&self, _size: Option<Size>) -> Result<()> {
        Err(crate::state::unsupported_window("set_min_size"))
    }

    fn set_max_size(&self, _size: Option<Size>) -> Result<()> {
        Err(crate::state::unsupported_window("set_max_size"))
    }

    fn set_size_constraints(&self, _constraints: WindowSizeConstraints) -> Result<()> {
        Err(crate::state::unsupported_window("set_size_constraints"))
    }

    fn set_position(&self, _position: Position) -> Result<()> {
        Err(crate::state::unsupported_window("set_position"))
    }

    fn set_fullscreen(&self, _fullscreen: bool) -> Result<()> {
        Err(crate::state::unsupported_window("set_fullscreen"))
    }

    fn set_fullscreen_on_monitor(&self, _position: PhysicalPosition<f64>) -> Result<()> {
        Err(crate::state::unsupported_window(
            "set_fullscreen_on_monitor",
        ))
    }

    #[cfg(target_os = "macos")]
    fn set_simple_fullscreen(&self, enable: bool) -> Result<()> {
        Err(crate::state::unsupported_window("set_simple_fullscreen"))
    }

    fn set_focus(&self) -> Result<()> {
        self.shared.send(LoopMessage::SetFocus)
    }

    fn set_focusable(&self, _focusable: bool) -> Result<()> {
        Err(crate::state::unsupported_window("set_focusable"))
    }

    fn set_icon(&self, _icon: Icon) -> Result<()> {
        Err(crate::state::unsupported_window("set_icon"))
    }

    fn set_skip_taskbar(&self, _skip: bool) -> Result<()> {
        Err(crate::state::unsupported_window("set_skip_taskbar"))
    }

    fn set_cursor_grab(&self, _grab: bool) -> Result<()> {
        Err(crate::state::unsupported_window("set_cursor_grab"))
    }

    fn set_cursor_visible(&self, _visible: bool) -> Result<()> {
        Err(crate::state::unsupported_window("set_cursor_visible"))
    }

    fn set_cursor_icon(&self, _icon: CursorIcon) -> Result<()> {
        Err(crate::state::unsupported_window("set_cursor_icon"))
    }

    fn set_cursor_position<Pos: Into<Position>>(&self, _position: Pos) -> Result<()> {
        Err(crate::state::unsupported_window("set_cursor_position"))
    }

    fn set_ignore_cursor_events(&self, _ignore: bool) -> Result<()> {
        Err(crate::state::unsupported_window("set_ignore_cursor_events"))
    }

    fn start_dragging(&self) -> Result<()> {
        Err(crate::state::unsupported_window("start_dragging"))
    }

    fn start_resize_dragging(&self, _direction: ResizeDirection) -> Result<()> {
        Err(crate::state::unsupported_window("start_resize_dragging"))
    }

    fn set_badge_count(
        &self,
        _count: Option<i64>,
        _desktop_filename: Option<String>,
    ) -> Result<()> {
        Err(crate::state::unsupported_window("set_badge_count"))
    }

    fn set_badge_label(&self, _label: Option<String>) -> Result<()> {
        Err(crate::state::unsupported_window("set_badge_label"))
    }

    fn set_overlay_icon(&self, _icon: Option<Icon>) -> Result<()> {
        Err(crate::state::unsupported_window("set_overlay_icon"))
    }

    fn set_progress_bar(&self, _progress_state: ProgressBarState) -> Result<()> {
        Err(crate::state::unsupported_window("set_progress_bar"))
    }

    fn set_title_bar_style(&self, _style: tauri_utils::TitleBarStyle) -> Result<()> {
        Err(crate::state::unsupported_window("set_title_bar_style"))
    }

    fn set_traffic_light_position(&self, _position: Position) -> Result<()> {
        Err(crate::state::unsupported_window(
            "set_traffic_light_position",
        ))
    }

    fn set_theme(&self, _theme: Option<Theme>) -> Result<()> {
        Err(crate::state::unsupported_window("set_theme"))
    }
}
