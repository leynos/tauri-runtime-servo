//! Dispatch Tauri and Servo work on the winit owner thread.

use super::*;
use crate::ServoRuntime;
use tauri_runtime::window::PendingWindow;

impl<T: UserEvent, F: FnMut(RunEvent<T>)> Runner<T, F> {
    pub(super) fn handle_message(&mut self, active: &ActiveEventLoop, event: LoopMessage<T>) {
        if !matches!(&event, LoopMessage::Wake) {
            self.shared.pending_commands.fetch_sub(1, Ordering::AcqRel);
        }
        match event {
            LoopMessage::Wake => self.pump_servo(),
            LoopMessage::User(event) => (self.callback)(RunEvent::UserEvent(event)),
            LoopMessage::Exit(code) => {
                self.exit_code = code;
                self.close(active);
            }
            LoopMessage::Task(task) => task(),
            LoopMessage::Create { pending, .. } => self.create_native(active, pending),
            LoopMessage::SetTitle(title) => self.set_title(title),
            LoopMessage::SetSize(size) => self.set_size(size),
            LoopMessage::SetFocus => {
                if let Some(native) = &self.native {
                    native.window.focus_window();
                }
            }
            LoopMessage::SetMinimized(minimized) => self.set_minimized(minimized),
            LoopMessage::SetVisible(visible) => self.set_visible(visible),
            LoopMessage::Navigate(url) => self.navigate(url),
            LoopMessage::Reload => {
                if let Some(native) = &self.native {
                    if let Some(webview) = native.webview.borrow().as_ref() {
                        webview.reload();
                    }
                }
            }
            LoopMessage::Close => self.close(active),
        }
    }

    fn pump_servo(&self) {
        self.shared.wake_pending.store(false, Ordering::Release);
        if let Some(native) = &self.native {
            native.servo.spin_event_loop();
        }
    }

    fn create_native(
        &mut self,
        active: &ActiveEventLoop,
        pending: PendingWindow<T, ServoRuntime<T>>,
    ) {
        if self.native.is_some() {
            error!("Rejected a second Servo window");
            return;
        }
        match Native::start(active, &self.shared, pending) {
            Ok(native) => {
                let mut snapshot = self.shared.snapshot.lock().unwrap();
                snapshot.label = native.label.clone();
                snapshot.title = native.window.title();
                let size = native.window.inner_size();
                snapshot.size = PhysicalSize::new(size.width, size.height);
                snapshot.scale_factor = native.window.scale_factor();
                drop(snapshot);
                self.native = Some(native);
            }
            Err(error) => {
                eprintln!("Servo window creation failed: {error}");
                error!(?error, "Servo window creation failed");
                self.exit_code = 1;
                active.exit();
            }
        }
    }

    fn set_title(&self, title: String) {
        if let Some(native) = &self.native {
            native.window.set_title(&title);
        }
    }

    fn set_size(&self, size: PhysicalSize<u32>) {
        if let Some(native) = &self.native {
            if let Some(actual_size) = native
                .window
                .request_inner_size(winit::dpi::PhysicalSize::new(size.width, size.height))
            {
                self.resize(actual_size);
            }
        }
    }

    fn set_minimized(&self, minimized: bool) {
        if let Some(native) = &self.native {
            native.window.set_minimized(minimized);
        }
        self.shared.snapshot.lock().unwrap().minimized = minimized;
    }

    fn set_visible(&self, visible: bool) {
        if let Some(native) = &self.native {
            native.window.set_visible(visible);
        }
        self.shared.snapshot.lock().unwrap().visible = visible;
    }

    fn navigate(&self, url: url::Url) {
        let Some(native) = &self.native else { return };
        if !servo_terminal_embed_probe::is_fixture_url(&url)
            || url.origin() != native.allowed_origin
        {
            warn!(%url, "Denied navigation outside fixture origin");
            return;
        }
        if let Some(webview) = native.webview.borrow().as_ref() {
            webview.load(url.clone());
        }
        self.shared.snapshot.lock().unwrap().url = url.to_string();
    }
}
