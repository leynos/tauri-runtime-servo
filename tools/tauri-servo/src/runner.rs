//! Winit event delivery for one Tauri-managed Servo window.

use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc;

use tauri_runtime::dpi::PhysicalSize;
use tauri_runtime::window::WindowEvent as TauriWindowEvent;
use tauri_runtime::{ExitRequestedEventAction, RunEvent, UserEvent};
use tracing::{error, warn};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;

use crate::native::Native;
use crate::state::{LoopMessage, Shared};
mod commands;
mod window_events;

use euclid::Scale;

pub(crate) struct Runner<T: UserEvent, F: FnMut(RunEvent<T>)> {
    shared: Arc<Shared<T>>,
    callback: F,
    native: Option<Rc<Native>>,
    ready: bool,
    is_occluded: bool,
    exit_code: i32,
}

impl<T: UserEvent, F: FnMut(RunEvent<T>)> Runner<T, F> {
    pub(crate) fn new(shared: Arc<Shared<T>>, callback: F) -> Self {
        Self {
            shared,
            callback,
            native: None,
            ready: false,
            is_occluded: false,
            exit_code: 0,
        }
    }

    pub(crate) fn exit_code(&self) -> i32 {
        self.exit_code
    }

    fn close(&mut self, active: &ActiveEventLoop) {
        let Some(native) = self.native.take() else {
            return;
        };
        native.close();
        (self.callback)(RunEvent::WindowEvent {
            label: native.label.clone(),
            event: TauriWindowEvent::Destroyed,
        });
        drop(native);
        let (tx, rx) = mpsc::channel();
        (self.callback)(RunEvent::ExitRequested {
            code: Some(self.exit_code),
            tx,
        });
        if matches!(rx.try_recv(), Ok(ExitRequestedEventAction::Prevent)) {
            warn!("Tauri deferred exit after the only Servo window closed");
            return;
        }
        active.exit();
    }

    fn window_event_for_tauri(&mut self, event: &WindowEvent) {
        let Some(native) = self.native.as_ref() else {
            return;
        };
        let mapped = match event {
            WindowEvent::Resized(size) => Some(TauriWindowEvent::Resized(PhysicalSize::new(
                size.width,
                size.height,
            ))),
            WindowEvent::Focused(focused) => Some(TauriWindowEvent::Focused(*focused)),
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                Some(TauriWindowEvent::ScaleFactorChanged {
                    scale_factor: *scale_factor,
                    new_inner_size: PhysicalSize::new(
                        native.window.inner_size().width,
                        native.window.inner_size().height,
                    ),
                })
            }
            _ => None,
        };
        if let Some(event) = mapped {
            (self.callback)(RunEvent::WindowEvent {
                label: native.label.clone(),
                event,
            });
        }
    }
}

impl<T: UserEvent, F: FnMut(RunEvent<T>)> ApplicationHandler<LoopMessage<T>> for Runner<T, F> {
    fn resumed(&mut self, _: &ActiveEventLoop) {
        if !self.ready {
            self.ready = true;
            (self.callback)(RunEvent::Ready);
        }
        (self.callback)(RunEvent::Resumed);
    }

    fn user_event(&mut self, active: &ActiveEventLoop, event: LoopMessage<T>) {
        self.handle_message(active, event);
    }

    fn window_event(
        &mut self,
        active: &ActiveEventLoop,
        id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        self.handle_window_event(active, id, event);
    }

    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        (self.callback)(RunEvent::MainEventsCleared);
    }

    fn exiting(&mut self, _: &ActiveEventLoop) {
        if let Some(native) = self.native.take() {
            native.close();
            drop(native);
        }
        (self.callback)(RunEvent::Exit);
    }
}
