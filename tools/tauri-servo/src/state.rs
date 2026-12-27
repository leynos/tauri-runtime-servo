//! Main-thread Servo ownership and thread-safe Tauri dispatch state.

use std::fmt;
use std::io;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use tauri_runtime::dpi::PhysicalSize;
use tauri_runtime::webview::DetachedWebview;
use tauri_runtime::window::{
    DetachedWindow, DetachedWindowWebview, PendingWindow, RawWindow, WindowId,
};
use tauri_runtime::{Error, UserEvent};
use winit::event_loop::{EventLoop, EventLoopProxy};

/// The configured one-window runtime; native Servo objects stay in the runner.
pub struct ServoRuntime<T: UserEvent> {
    pub(crate) loop_: EventLoop<LoopMessage<T>>,
    pub(crate) shared: Arc<Shared<T>>,
}

impl<T: UserEvent> fmt::Debug for ServoRuntime<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ServoRuntime").finish_non_exhaustive()
    }
}

#[derive(Debug)]
pub(crate) struct Shared<T: UserEvent> {
    pub(crate) proxy: EventLoopProxy<LoopMessage<T>>,
    pub(crate) has_window: AtomicBool,
    pub(crate) wake_pending: AtomicBool,
    pub(crate) pending_commands: AtomicUsize,
    pub(crate) snapshot: Arc<Mutex<WindowSnapshot>>,
}

#[derive(Debug, Clone)]
pub(crate) struct WindowSnapshot {
    pub(crate) label: String,
    pub(crate) url: String,
    pub(crate) title: String,
    pub(crate) size: PhysicalSize<u32>,
    pub(crate) scale_factor: f64,
    pub(crate) focused: bool,
    pub(crate) minimized: bool,
    pub(crate) visible: bool,
}

impl Default for WindowSnapshot {
    fn default() -> Self {
        Self {
            label: String::from("main"),
            url: String::new(),
            title: String::from("Velocetty Servo"),
            size: PhysicalSize::new(800, 600),
            scale_factor: 1.0,
            focused: false,
            minimized: false,
            visible: true,
        }
    }
}

pub(crate) enum LoopMessage<T: UserEvent> {
    Wake,
    User(T),
    Exit(i32),
    Task(Box<dyn FnOnce() + Send>),
    Create {
        pending: PendingWindow<T, ServoRuntime<T>>,
    },
    SetTitle(String),
    SetSize(PhysicalSize<u32>),
    SetFocus,
    SetMinimized(bool),
    SetVisible(bool),
    Navigate(url::Url),
    Reload,
    Close,
}

impl<T: UserEvent> fmt::Debug for LoopMessage<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Wake => f.write_str("Wake"),
            Self::User(_) => f.write_str("User"),
            Self::Exit(_) => f.write_str("Exit"),
            Self::Task(_) => f.write_str("Task"),
            Self::Create { .. } => f.write_str("Create"),
            Self::SetTitle(_) => f.write_str("SetTitle"),
            Self::SetSize(_) => f.write_str("SetSize"),
            Self::SetFocus => f.write_str("SetFocus"),
            Self::SetMinimized(_) => f.write_str("SetMinimized"),
            Self::SetVisible(_) => f.write_str("SetVisible"),
            Self::Navigate(_) => f.write_str("Navigate"),
            Self::Reload => f.write_str("Reload"),
            Self::Close => f.write_str("Close"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ServoHandle<T: UserEvent> {
    pub(crate) shared: Arc<Shared<T>>,
}

#[derive(Debug, Clone)]
pub struct ServoProxy<T: UserEvent> {
    pub(crate) shared: Arc<Shared<T>>,
}

#[derive(Debug, Clone)]
pub struct ServoWindowDispatch<T: UserEvent> {
    pub(crate) shared: Arc<Shared<T>>,
}

#[derive(Debug, Clone)]
pub struct ServoWebviewDispatch<T: UserEvent> {
    pub(crate) shared: Arc<Shared<T>>,
}

pub(crate) fn unsupported_window(operation: &str) -> Error {
    Error::CreateWindow(Box::new(io::Error::new(
        io::ErrorKind::Unsupported,
        format!("Servo runtime does not support window operation {operation}"),
    )))
}

pub(crate) fn unsupported_webview(operation: &str) -> Error {
    Error::CreateWebview(Box::new(io::Error::new(
        io::ErrorKind::Unsupported,
        format!("Servo runtime does not support webview operation {operation}"),
    )))
}

impl<T: UserEvent> tauri_runtime::EventLoopProxy<T> for ServoProxy<T> {
    fn send_event(&self, event: T) -> tauri_runtime::Result<()> {
        self.shared.send(LoopMessage::User(event))
    }
}

impl<T: UserEvent> Shared<T> {
    pub(crate) fn send(&self, event: LoopMessage<T>) -> tauri_runtime::Result<()> {
        let is_command = !matches!(&event, LoopMessage::Wake);
        if is_command {
            reserve_command(&self.pending_commands)?;
        }
        if self.proxy.send_event(event).is_err() {
            if is_command {
                self.pending_commands.fetch_sub(1, Ordering::AcqRel);
            }
            return Err(Error::EventLoopClosed);
        }
        Ok(())
    }

    pub(crate) fn reserve_window(&self) -> tauri_runtime::Result<()> {
        self.has_window
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map(|_| ())
            .map_err(|_| unsupported_window("create a second window"))
    }

    pub(crate) fn run_task(
        &self,
        task: impl FnOnce() + Send + 'static,
    ) -> tauri_runtime::Result<()> {
        self.send(LoopMessage::Task(Box::new(task)))
    }
}

const MAX_PENDING_COMMANDS: usize = 256;

fn reserve_command(pending: &AtomicUsize) -> tauri_runtime::Result<()> {
    pending
        .try_update(Ordering::AcqRel, Ordering::Acquire, |count| {
            (count < MAX_PENDING_COMMANDS).then_some(count + 1)
        })
        .map(|_| ())
        .map_err(|_| {
            Error::CreateWindow(Box::new(io::Error::other(
                "Servo runtime dispatch queue is full",
            )))
        })
}

pub(crate) fn create_window<T: UserEvent, F: Fn(RawWindow) + Send + 'static>(
    shared: &Arc<Shared<T>>,
    pending: PendingWindow<T, ServoRuntime<T>>,
    after_window_creation: Option<F>,
) -> tauri_runtime::Result<DetachedWindow<T, ServoRuntime<T>>> {
    if after_window_creation.is_some() {
        return Err(unsupported_window("GTK raw-window callback"));
    }
    pending.window_builder.clone().into_attributes()?;
    let pending_webview = pending
        .webview
        .as_ref()
        .ok_or_else(|| unsupported_webview("window without a WebView"))?;
    let url = url::Url::parse(&pending_webview.url)
        .map_err(|error| Error::CreateWebview(Box::new(error)))?;
    crate::native::validate_loopback(&url)?;
    shared.reserve_window()?;
    shared.snapshot.lock().unwrap().url = url.to_string();
    let id = WindowId::from(1);
    let webview = DetachedWindowWebview {
        webview: DetachedWebview {
            label: pending_webview.label.clone(),
            dispatcher: ServoWebviewDispatch {
                shared: shared.clone(),
            },
        },
        use_https_scheme: pending_webview.webview_attributes.use_https_scheme,
        devtools: pending_webview.webview_attributes.devtools,
    };
    let detached = DetachedWindow {
        id,
        label: pending.label.clone(),
        dispatcher: ServoWindowDispatch {
            shared: shared.clone(),
        },
        webview: Some(webview),
    };
    if let Err(error) = shared.send(LoopMessage::Create { pending }) {
        shared.has_window.store(false, Ordering::Release);
        return Err(error);
    }
    Ok(detached)
}

#[cfg(test)]
mod tests {
    use super::{MAX_PENDING_COMMANDS, reserve_command};
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn dispatch_count_stays_bounded_and_reopens_after_drain() {
        let pending = AtomicUsize::new(0);
        for _ in 0..MAX_PENDING_COMMANDS {
            reserve_command(&pending).unwrap();
        }
        assert!(reserve_command(&pending).is_err());
        assert_eq!(pending.load(Ordering::Acquire), MAX_PENDING_COMMANDS);
        pending.fetch_sub(1, Ordering::AcqRel);
        assert!(reserve_command(&pending).is_ok());
    }
}
