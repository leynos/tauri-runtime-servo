//! The small set of native window settings supported by the Servo experiment.

use tauri_utils::config::{Color, WindowConfig};
use winit::dpi::{LogicalPosition, LogicalSize};
use winit::window::{Icon as WinitIcon, WindowAttributes};

use tauri_runtime::window::*;
use tauri_runtime::{self as rt, *};
use tauri_utils::Theme;

#[derive(Debug, Clone)]
pub struct ServoWindowBuilder {
    pub(crate) title: String,
    pub(crate) size: LogicalSize<f64>,
    pub(crate) position: Option<LogicalPosition<f64>>,
    pub(crate) visible: bool,
    pub(crate) resizable: bool,
    pub(crate) maximized: bool,
    pub(crate) decorations: bool,
    icon: Option<WinitIcon>,
    unsupported: Option<&'static str>,
}

impl ServoWindowBuilder {
    fn reject(mut self, operation: &'static str) -> Self {
        self.unsupported.get_or_insert(operation);
        self
    }

    pub(crate) fn into_attributes(self) -> rt::Result<WindowAttributes> {
        if let Some(operation) = self.unsupported {
            return Err(crate::state::unsupported_window(operation));
        }
        let mut attributes = WindowAttributes::default()
            .with_title(self.title)
            .with_inner_size(self.size)
            .with_visible(self.visible)
            .with_resizable(self.resizable)
            .with_maximized(self.maximized)
            .with_decorations(self.decorations)
            .with_window_icon(self.icon);
        if let Some(position) = self.position {
            attributes = attributes.with_position(position);
        }
        Ok(attributes)
    }
}

mod config;

impl WindowBuilderBase for ServoWindowBuilder {}

impl WindowBuilder for ServoWindowBuilder {
    fn new() -> Self {
        Self {
            title: String::from("Velocetty Servo"),
            size: LogicalSize::new(800.0, 600.0),
            position: None,
            visible: true,
            resizable: true,
            maximized: false,
            decorations: true,
            icon: None,
            unsupported: None,
        }
    }

    fn with_config(config: &WindowConfig) -> Self {
        config::from_config(config)
    }

    fn center(self) -> Self {
        self.reject("center")
    }

    fn position(self, x: f64, y: f64) -> Self {
        Self {
            position: Some(LogicalPosition::new(x, y)),
            ..self
        }
    }

    fn inner_size(self, width: f64, height: f64) -> Self {
        Self {
            size: LogicalSize::new(width, height),
            ..self
        }
    }

    fn min_inner_size(self, _min_width: f64, _min_height: f64) -> Self {
        self.reject("min_inner_size")
    }

    fn max_inner_size(self, _max_width: f64, _max_height: f64) -> Self {
        self.reject("max_inner_size")
    }

    fn inner_size_constraints(self, _constraints: WindowSizeConstraints) -> Self {
        self.reject("inner_size_constraints")
    }

    fn prevent_overflow(self) -> Self {
        self.reject("prevent_overflow")
    }

    fn prevent_overflow_with_margin(self, _margin: dpi::Size) -> Self {
        self.reject("prevent_overflow_with_margin")
    }

    fn resizable(self, resizable: bool) -> Self {
        Self { resizable, ..self }
    }

    fn maximizable(self, maximizable: bool) -> Self {
        if maximizable {
            self
        } else {
            self.reject("disable maximize")
        }
    }

    fn minimizable(self, minimizable: bool) -> Self {
        if minimizable {
            self
        } else {
            self.reject("disable minimize")
        }
    }

    fn closable(self, closable: bool) -> Self {
        if closable {
            self
        } else {
            self.reject("disable close")
        }
    }

    fn title<S: Into<String>>(self, title: S) -> Self {
        Self {
            title: title.into(),
            ..self
        }
    }

    fn fullscreen(self, fullscreen: bool) -> Self {
        if fullscreen {
            self.reject("fullscreen")
        } else {
            self
        }
    }

    fn focused(self, focused: bool) -> Self {
        if focused {
            self
        } else {
            self.reject("initial focus disabled")
        }
    }

    fn focusable(self, focusable: bool) -> Self {
        if focusable {
            self
        } else {
            self.reject("unfocusable window")
        }
    }

    fn maximized(self, maximized: bool) -> Self {
        Self { maximized, ..self }
    }

    fn visible(self, visible: bool) -> Self {
        Self { visible, ..self }
    }

    fn transparent(self, transparent: bool) -> Self {
        if transparent {
            self.reject("transparent")
        } else {
            self
        }
    }

    fn decorations(self, decorations: bool) -> Self {
        Self {
            decorations,
            ..self
        }
    }

    fn always_on_bottom(self, always_on_bottom: bool) -> Self {
        if always_on_bottom {
            self.reject("always_on_bottom")
        } else {
            self
        }
    }

    fn always_on_top(self, always_on_top: bool) -> Self {
        if always_on_top {
            self.reject("always_on_top")
        } else {
            self
        }
    }

    fn visible_on_all_workspaces(self, visible_on_all_workspaces: bool) -> Self {
        if visible_on_all_workspaces {
            self.reject("visible_on_all_workspaces")
        } else {
            self
        }
    }

    fn content_protected(self, protected: bool) -> Self {
        if protected {
            self.reject("content_protected")
        } else {
            self
        }
    }

    fn icon(mut self, icon: Icon) -> rt::Result<Self> {
        self.icon = Some(
            WinitIcon::from_rgba(icon.rgba.into_owned(), icon.width, icon.height)
                .map_err(|error| rt::Error::CreateWindow(Box::new(error)))?,
        );
        Ok(self)
    }

    fn skip_taskbar(self, skip: bool) -> Self {
        if skip {
            self.reject("skip_taskbar")
        } else {
            self
        }
    }

    fn background_color(self, _color: Color) -> Self {
        self.reject("background_color")
    }

    fn shadow(self, enable: bool) -> Self {
        if enable {
            self
        } else {
            self.reject("disable shadow")
        }
    }

    #[cfg(windows)]
    fn owner(self, owner: HWND) -> Self {
        self.reject("owner")
    }

    #[cfg(windows)]
    fn parent(self, parent: HWND) -> Self {
        self.reject("parent")
    }

    #[cfg(target_os = "macos")]
    fn parent(self, parent: *mut std::ffi::c_void) -> Self {
        self.reject("parent")
    }

    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    fn transient_for(self, _parent: *mut std::ffi::c_void) -> Self {
        self.reject("transient_for")
    }

    #[cfg(windows)]
    fn drag_and_drop(self, enabled: bool) -> Self {
        self.reject("drag_and_drop")
    }

    #[cfg(target_os = "macos")]
    fn title_bar_style(self, style: tauri_utils::TitleBarStyle) -> Self {
        self.reject("title_bar_style")
    }

    #[cfg(target_os = "macos")]
    fn traffic_light_position<P: Into<dpi::Position>>(self, position: P) -> Self {
        self.reject("traffic_light_position")
    }

    #[cfg(target_os = "macos")]
    fn hidden_title(self, hidden: bool) -> Self {
        self.reject("hidden_title")
    }

    #[cfg(target_os = "macos")]
    fn tabbing_identifier(self, identifier: &str) -> Self {
        self.reject("tabbing_identifier")
    }

    fn theme(self, theme: Option<Theme>) -> Self {
        if theme.is_some() {
            self.reject("theme")
        } else {
            self
        }
    }

    fn has_icon(&self) -> bool {
        false
    }

    fn get_theme(&self) -> Option<Theme> {
        None
    }

    fn window_classname<S: Into<String>>(self, _window_classname: S) -> Self {
        self.reject("window_classname")
    }

    fn no_redirection_bitmap(self, enable: bool) -> Self {
        if enable {
            self.reject("no_redirection_bitmap")
        } else {
            self
        }
    }

    #[cfg(target_os = "android")]
    fn activity_name<S: Into<String>>(self, class_name: S) -> Self {
        self.reject("activity_name")
    }

    #[cfg(target_os = "android")]
    fn created_by_activity_name<S: Into<String>>(self, class_name: S) -> Self {
        self.reject("created_by_activity_name")
    }

    #[cfg(target_os = "ios")]
    fn requested_by_scene_identifier<S: Into<String>>(self, identifier: S) -> Self {
        self.reject("requested_by_scene_identifier")
    }
}

#[cfg(test)]
mod tests;
