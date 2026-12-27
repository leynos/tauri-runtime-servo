//! Tests for the accepted and rejected native window settings.

use super::*;

#[test]
fn ordinary_single_window_settings_are_accepted() {
    let builder = ServoWindowBuilder::new()
        .title("Fixture")
        .inner_size(800.0, 600.0)
        .resizable(true);
    assert!(builder.into_attributes().is_ok());
}

#[test]
fn unsupported_options_fail_at_window_creation() {
    let result = ServoWindowBuilder::new()
        .transparent(true)
        .into_attributes();
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("transparent"));
}

#[test]
fn default_tauri_window_config_is_supported() {
    assert!(
        ServoWindowBuilder::with_config(&WindowConfig::default())
            .into_attributes()
            .is_ok()
    );
}

#[test]
fn tauri_icon_is_converted_for_the_native_window() {
    let icon = Icon {
        rgba: std::borrow::Cow::Owned(vec![10, 20, 30, 255]),
        width: 1,
        height: 1,
    };
    let attributes = ServoWindowBuilder::new()
        .icon(icon)
        .unwrap()
        .into_attributes()
        .unwrap();
    assert!(attributes.window_icon.is_some());
}
