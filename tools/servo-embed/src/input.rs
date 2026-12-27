/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Forward native input to the single embedded WebView.

use std::cell::Cell;
use std::str::FromStr;

use servo::{
    Code, DevicePoint, ImeEvent, InputEvent, Key, KeyState, KeyboardEvent, Location, Modifiers,
    MouseButton as ServoButton, MouseButtonAction, MouseButtonEvent, MouseMoveEvent, NamedKey,
    WebView, WheelDelta, WheelEvent, WheelMode,
};
use winit::event::{ElementState, Ime, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};
use winit::keyboard::{
    Key as WinitKey, KeyCode, ModifiersState, NamedKey as WinitNamedKey, PhysicalKey,
};

/// Tracks cursor and modifier state for one native window.
#[derive(Default)]
pub struct InputState {
    cursor: Cell<DevicePoint>,
    modifiers: Cell<ModifiersState>,
}

impl InputState {
    /// Deliver a native window event to its focused Servo WebView.
    ///
    /// The caller owns focus and calls `Servo::spin_event_loop` after delivery.
    ///
    /// ```no_run
    /// use servo::WebView;
    /// use servo_terminal_embed_probe::input::InputState;
    /// use winit::event::WindowEvent;
    ///
    /// fn deliver(input: &InputState, event: WindowEvent, webview: &WebView) {
    ///     input.forward(event, webview);
    /// }
    /// ```
    pub fn forward(&self, event: WindowEvent, webview: &WebView) {
        match event {
            WindowEvent::ModifiersChanged(state) => self.modifiers.set(state.state()),
            WindowEvent::KeyboardInput { event, .. } => {
                let key = keyboard_event(&event, self.modifiers.get());
                webview.notify_input_event(InputEvent::Keyboard(key));
            }
            WindowEvent::CursorMoved { position, .. } => {
                let cursor = DevicePoint::new(position.x as f32, position.y as f32);
                self.cursor.set(cursor);
                webview
                    .notify_input_event(InputEvent::MouseMove(MouseMoveEvent::new(cursor.into())));
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let action = match state {
                    ElementState::Pressed => MouseButtonAction::Down,
                    ElementState::Released => MouseButtonAction::Up,
                };
                webview.notify_input_event(InputEvent::MouseButton(MouseButtonEvent::new(
                    action,
                    servo_button(button),
                    self.cursor.get().into(),
                )));
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (x, y, mode) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => {
                        (f64::from(x), f64::from(y), WheelMode::DeltaLine)
                    }
                    MouseScrollDelta::PixelDelta(pos) => (pos.x, pos.y, WheelMode::DeltaPixel),
                };
                webview.notify_input_event(InputEvent::Wheel(WheelEvent::new(
                    WheelDelta { x, y, z: 0.0, mode },
                    self.cursor.get().into(),
                    modifiers(self.modifiers.get()),
                )));
            }
            WindowEvent::Ime(ime) => {
                if let Some(event) = ime_from_winit(ime) {
                    webview.notify_input_event(InputEvent::Ime(event));
                }
            }
            WindowEvent::Focused(focused) => webview.set_focused(focused),
            _ => {}
        }
    }
}

fn ime_from_winit(ime: Ime) -> Option<ImeEvent> {
    match ime {
        Ime::Preedit(text, range) if !text.is_empty() => Some(ImeEvent::Update(text, range)),
        Ime::Commit(text) => Some(ImeEvent::Commit(text)),
        Ime::Enabled | Ime::Disabled | Ime::Preedit(..) => None,
    }
}

fn keyboard_event(event: &KeyEvent, state: ModifiersState) -> KeyboardEvent {
    let key = key_from_winit(&event.logical_key);
    let code = code_from_winit(event.physical_key);
    let location = match event.location {
        winit::keyboard::KeyLocation::Left => Location::Left,
        winit::keyboard::KeyLocation::Right => Location::Right,
        winit::keyboard::KeyLocation::Numpad => Location::Numpad,
        _ => Location::Standard,
    };
    let key_state = match event.state {
        ElementState::Pressed => KeyState::Down,
        ElementState::Released => KeyState::Up,
    };
    KeyboardEvent::new_without_event(
        key_state,
        key,
        code,
        location,
        modifiers(state),
        event.repeat,
        false,
    )
}

fn code_from_winit(physical_key: PhysicalKey) -> Code {
    match physical_key {
        PhysicalKey::Code(KeyCode::SuperLeft) => Code::MetaLeft,
        PhysicalKey::Code(KeyCode::SuperRight) => Code::MetaRight,
        PhysicalKey::Code(code) => {
            Code::from_str(&format!("{code:?}")).unwrap_or(Code::Unidentified)
        }
        _ => Code::Unidentified,
    }
}

fn key_from_winit(logical_key: &WinitKey) -> Key {
    match logical_key {
        WinitKey::Character(text) => Key::Character(text.to_string()),
        // A named Space must still produce a printable DOM key for xterm.js.
        WinitKey::Named(WinitNamedKey::Space) => Key::Character(" ".to_string()),
        WinitKey::Named(named) => Key::Named(match named {
            WinitNamedKey::Shift => NamedKey::Shift,
            WinitNamedKey::Control => NamedKey::Control,
            WinitNamedKey::Alt => NamedKey::Alt,
            WinitNamedKey::Meta => NamedKey::Meta,
            WinitNamedKey::Enter => NamedKey::Enter,
            WinitNamedKey::Backspace => NamedKey::Backspace,
            WinitNamedKey::Tab => NamedKey::Tab,
            WinitNamedKey::Escape => NamedKey::Escape,
            WinitNamedKey::ArrowLeft => NamedKey::ArrowLeft,
            WinitNamedKey::ArrowRight => NamedKey::ArrowRight,
            WinitNamedKey::ArrowUp => NamedKey::ArrowUp,
            WinitNamedKey::ArrowDown => NamedKey::ArrowDown,
            WinitNamedKey::Home => NamedKey::Home,
            WinitNamedKey::End => NamedKey::End,
            WinitNamedKey::Delete => NamedKey::Delete,
            WinitNamedKey::Insert => NamedKey::Insert,
            WinitNamedKey::PageUp => NamedKey::PageUp,
            WinitNamedKey::PageDown => NamedKey::PageDown,
            WinitNamedKey::F1 => NamedKey::F1,
            WinitNamedKey::F2 => NamedKey::F2,
            WinitNamedKey::F3 => NamedKey::F3,
            WinitNamedKey::F4 => NamedKey::F4,
            WinitNamedKey::F5 => NamedKey::F5,
            WinitNamedKey::F6 => NamedKey::F6,
            WinitNamedKey::F7 => NamedKey::F7,
            WinitNamedKey::F8 => NamedKey::F8,
            WinitNamedKey::F9 => NamedKey::F9,
            WinitNamedKey::F10 => NamedKey::F10,
            WinitNamedKey::F11 => NamedKey::F11,
            WinitNamedKey::F12 => NamedKey::F12,
            _ => NamedKey::Unidentified,
        }),
        _ => Key::Named(NamedKey::Unidentified),
    }
}

fn modifiers(state: ModifiersState) -> Modifiers {
    let mut result = Modifiers::empty();
    result.set(Modifiers::CONTROL, state.control_key());
    result.set(Modifiers::SHIFT, state.shift_key());
    result.set(Modifiers::ALT, state.alt_key());
    result.set(Modifiers::META, state.super_key());
    result
}

fn servo_button(button: MouseButton) -> ServoButton {
    match button {
        MouseButton::Left => ServoButton::Primary,
        MouseButton::Right => ServoButton::Secondary,
        MouseButton::Middle => ServoButton::Auxiliary,
        MouseButton::Back => ServoButton::Back,
        MouseButton::Forward => ServoButton::Forward,
        MouseButton::Other(number) => ServoButton::Other(number),
    }
}

#[cfg(test)]
mod tests {
    use super::{code_from_winit, ime_from_winit, key_from_winit};
    use servo::{Code, ImeEvent, Key, NamedKey};
    use winit::event::Ime;
    use winit::keyboard::{Key as WinitKey, KeyCode, NamedKey as WinitNamedKey, PhysicalKey};

    #[test]
    fn space_remains_printable() {
        assert_eq!(
            key_from_winit(&WinitKey::Named(WinitNamedKey::Space)),
            Key::Character(" ".to_string())
        );
    }

    #[test]
    fn terminal_navigation_and_function_keys_survive_conversion() {
        let pairs = [
            (WinitNamedKey::Home, NamedKey::Home),
            (WinitNamedKey::End, NamedKey::End),
            (WinitNamedKey::Delete, NamedKey::Delete),
            (WinitNamedKey::Insert, NamedKey::Insert),
            (WinitNamedKey::PageUp, NamedKey::PageUp),
            (WinitNamedKey::PageDown, NamedKey::PageDown),
            (WinitNamedKey::F1, NamedKey::F1),
            (WinitNamedKey::F2, NamedKey::F2),
            (WinitNamedKey::F3, NamedKey::F3),
            (WinitNamedKey::F4, NamedKey::F4),
            (WinitNamedKey::F5, NamedKey::F5),
            (WinitNamedKey::F6, NamedKey::F6),
            (WinitNamedKey::F7, NamedKey::F7),
            (WinitNamedKey::F8, NamedKey::F8),
            (WinitNamedKey::F9, NamedKey::F9),
            (WinitNamedKey::F10, NamedKey::F10),
            (WinitNamedKey::F11, NamedKey::F11),
            (WinitNamedKey::F12, NamedKey::F12),
        ];
        for (winit_key, servo_key) in pairs {
            assert_eq!(
                key_from_winit(&WinitKey::Named(winit_key)),
                Key::Named(servo_key)
            );
        }
    }

    #[test]
    fn physical_terminal_keys_keep_dom_codes() {
        for (winit_code, servo_code) in [
            (KeyCode::Space, Code::Space),
            (KeyCode::Home, Code::Home),
            (KeyCode::PageDown, Code::PageDown),
            (KeyCode::F1, Code::F1),
            (KeyCode::F12, Code::F12),
            (KeyCode::SuperLeft, Code::MetaLeft),
        ] {
            assert_eq!(code_from_winit(PhysicalKey::Code(winit_code)), servo_code);
        }
    }

    #[test]
    fn a_non_ime_x11_context_does_not_blur_the_webview() {
        assert!(ime_from_winit(Ime::Disabled).is_none());
        assert!(matches!(
            ime_from_winit(Ime::Commit("é".to_string())),
            Some(ImeEvent::Commit(text)) if text == "é"
        ));
    }
}
