//! Native surface, input, and close-event handling.

use super::*;
use servo::RenderingContext;

impl<T: UserEvent, F: FnMut(RunEvent<T>)> Runner<T, F> {
    pub(super) fn handle_window_event(
        &mut self,
        active: &ActiveEventLoop,
        id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        let Some(native) = &self.native else { return };
        if native.window.id() != id {
            return;
        }
        if let WindowEvent::CloseRequested = event {
            self.request_close(active);
            return;
        }
        self.window_event_for_tauri(&event);
        match event {
            WindowEvent::RedrawRequested => self.paint(),
            WindowEvent::Resized(size) => self.resize(size),
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                self.set_scale_factor(scale_factor)
            }
            WindowEvent::Focused(focused) => self.set_focused(focused),
            WindowEvent::Occluded(occluded) => self.set_occluded(occluded),
            other => self.forward_input(other),
        }
        if let Some(native) = &self.native {
            native.servo.spin_event_loop();
        }
    }

    fn request_close(&mut self, active: &ActiveEventLoop) {
        let Some(native) = &self.native else { return };
        let (tx, rx) = mpsc::channel();
        (self.callback)(RunEvent::WindowEvent {
            label: native.label.clone(),
            event: TauriWindowEvent::CloseRequested { signal_tx: tx },
        });
        if rx.try_recv() != Ok(true) {
            self.close(active);
        }
    }

    fn paint(&self) {
        let Some(native) = &self.native else { return };
        let size = native.window.inner_size();
        if self.is_occluded {
            return;
        }
        if is_zero_size(size) {
            return;
        }
        if let Some(webview) = native.webview.borrow().as_ref() {
            webview.paint();
            native.rendering_context.present();
        }
    }

    pub(super) fn resize(&self, size: winit::dpi::PhysicalSize<u32>) {
        self.shared.snapshot.lock().unwrap().size = PhysicalSize::new(size.width, size.height);
        if is_zero_size(size) {
            return;
        }
        if let Some(native) = &self.native {
            if let Some(webview) = native.webview.borrow().as_ref() {
                webview.resize(size);
            }
            native.window.request_redraw();
        }
    }

    fn set_scale_factor(&self, scale_factor: f64) {
        self.shared.snapshot.lock().unwrap().scale_factor = scale_factor;
        if let Some(native) = &self.native {
            if let Some(webview) = native.webview.borrow().as_ref() {
                webview.set_hidpi_scale_factor(Scale::new(scale_factor as f32));
            }
            self.resize(native.window.inner_size());
        }
    }

    fn set_focused(&self, focused: bool) {
        self.shared.snapshot.lock().unwrap().focused = focused;
        self.forward_input(WindowEvent::Focused(focused));
    }

    fn set_occluded(&mut self, occluded: bool) {
        self.is_occluded = occluded;
        if let Some(native) = &self.native {
            if let Some(minimized) = native.window.is_minimized() {
                self.shared.snapshot.lock().unwrap().minimized = minimized;
            }
            if !occluded {
                native.window.request_redraw();
            }
        }
    }

    fn forward_input(&self, event: WindowEvent) {
        if let Some(native) = &self.native {
            if let Some(webview) = native.webview.borrow().as_ref() {
                native.input.forward(event, webview);
            }
        }
    }
}

fn is_zero_size(size: winit::dpi::PhysicalSize<u32>) -> bool {
    size.width == 0 || size.height == 0
}
