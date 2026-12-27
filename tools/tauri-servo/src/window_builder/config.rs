//! Reject unsupported configured window options before native creation.

use super::*;

pub(super) fn from_config(config: &WindowConfig) -> ServoWindowBuilder {
    let mut builder = ServoWindowBuilder::new()
        .title(config.title.clone())
        .inner_size(config.width, config.height)
        .resizable(config.resizable)
        .maximizable(config.maximizable)
        .minimizable(config.minimizable)
        .closable(config.closable)
        .focused(config.focus)
        .focusable(config.focusable)
        .visible(config.visible)
        .maximized(config.maximized)
        .decorations(config.decorations)
        .transparent(config.transparent)
        .always_on_top(config.always_on_top)
        .always_on_bottom(config.always_on_bottom)
        .visible_on_all_workspaces(config.visible_on_all_workspaces)
        .content_protected(config.content_protected)
        .skip_taskbar(config.skip_taskbar)
        .shadow(config.shadow);
    if let (Some(x), Some(y)) = (config.x, config.y) {
        builder = builder.position(x, y);
    } else if config.x.is_some() || config.y.is_some() {
        builder = builder.reject("incomplete initial position");
    }
    let requested = [
        ("center", config.center),
        ("fullscreen", config.fullscreen),
        (
            "minimum size",
            config.min_width.is_some() || config.min_height.is_some(),
        ),
        (
            "maximum size",
            config.max_width.is_some() || config.max_height.is_some(),
        ),
        ("prevent_overflow", config.prevent_overflow.is_some()),
        ("theme override", config.theme.is_some()),
        ("window class", config.window_classname.is_some()),
        ("window effects", config.window_effects.is_some()),
        ("parent window", config.parent.is_some()),
    ];
    if let Some((operation, _)) = requested.into_iter().find(|(_, requested)| *requested) {
        builder = builder.reject(operation);
    }
    builder
}
