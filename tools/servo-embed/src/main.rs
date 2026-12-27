/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! A one-window Servo embedding probe for the Velocetty browser fixture.

use std::cell::RefCell;
use std::error::Error;
use std::rc::Rc;

use euclid::Scale;
use servo::{
    NavigationRequest, Preferences, RenderingContext, Servo, ServoBuilder, WebView, WebViewBuilder,
    WindowRenderingContext,
};
use servo_terminal_embed_probe::input::InputState;
use tracing::warn;
use url::Url;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use winit::window::Window;

fn fixture_url() -> Result<Url, Box<dyn Error>> {
    let raw = std::env::args()
        .nth(1)
        .ok_or("Pass one loopback fixture URL")?;
    if std::env::args().nth(2).is_some() {
        return Err("Pass exactly one URL".into());
    }
    parse_fixture_url(&raw)
}

fn parse_fixture_url(raw: &str) -> Result<Url, Box<dyn Error>> {
    let url = Url::parse(raw)?;
    if url.scheme() != "http"
        || url.host_str() != Some("127.0.0.1")
        || url.port().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err("The fixture must use HTTP on 127.0.0.1 with an explicit port".into());
    }
    Ok(url)
}

fn main() -> Result<(), Box<dyn Error>> {
    let url = fixture_url()?;
    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .map_err(|_| "Could not install the TLS provider")?;
    let event_loop = EventLoop::with_user_event().build()?;
    let waker = Waker::new(&event_loop);
    event_loop.run_app(&mut App::Initial { waker, url })?;
    Ok(())
}

struct AppState {
    webview: RefCell<Option<WebView>>,
    servo: Servo,
    rendering_context: Rc<WindowRenderingContext>,
    window: Window,
    allowed_origin: url::Origin,
    input: InputState,
}

impl servo::WebViewDelegate for AppState {
    fn notify_new_frame_ready(&self, _: WebView) {
        self.window.request_redraw();
    }

    fn request_navigation(&self, _: WebView, request: NavigationRequest) {
        if request.url.origin() == self.allowed_origin {
            request.allow();
        } else {
            warn!(url = %request.url, "Denied navigation outside fixture origin");
            request.deny();
        }
    }
}

enum App {
    Initial { waker: Waker, url: Url },
    Running(Rc<AppState>),
}

impl App {
    fn start(
        event_loop: &ActiveEventLoop,
        waker: &Waker,
        url: Url,
    ) -> Result<Self, Box<dyn Error>> {
        let display = event_loop.display_handle()?;
        let window = event_loop
            .create_window(Window::default_attributes().with_title("Velocetty Servo probe"))?;
        let handle = window.window_handle()?;
        let rendering_context = Rc::new(
            WindowRenderingContext::new(display, handle, window.inner_size()).map_err(|error| {
                std::io::Error::other(format!("Surface creation failed: {error:?}"))
            })?,
        );
        rendering_context
            .make_current()
            .map_err(|error| std::io::Error::other(format!("Surface binding failed: {error:?}")))?;

        let mut preferences = Preferences::default();
        preferences.dom_webgl2_enabled = true;
        preferences.dom_intersection_observer_enabled = true;
        let servo = ServoBuilder::default()
            .preferences(preferences)
            .event_loop_waker(Box::new(waker.clone()))
            .build();
        servo.setup_logging();
        let state = Rc::new(AppState {
            webview: RefCell::new(None),
            servo,
            rendering_context,
            window,
            allowed_origin: url.origin(),
            input: InputState::default(),
        });
        let webview = WebViewBuilder::new(&state.servo, state.rendering_context.clone())
            .url(url)
            .hidpi_scale_factor(Scale::new(state.window.scale_factor() as f32))
            .delegate(state.clone())
            .build();
        webview.set_focused(true);
        *state.webview.borrow_mut() = Some(webview);
        state.servo.spin_event_loop();
        state.window.request_redraw();
        Ok(Self::Running(state))
    }
}

impl ApplicationHandler<WakerEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if let Self::Initial { waker, url } = self {
            match Self::start(event_loop, waker, url.clone()) {
                Ok(running) => *self = running,
                Err(error) => {
                    eprintln!("Servo embedding failed: {error}");
                    event_loop.exit();
                }
            }
        }
    }

    fn user_event(&mut self, _: &ActiveEventLoop, _: WakerEvent) {
        if let Self::Running(state) = self {
            state.servo.spin_event_loop();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _: winit::window::WindowId,
        event: WindowEvent,
    ) {
        let Self::Running(state) = self else { return };
        match event {
            WindowEvent::CloseRequested => {
                // The WebView delegate owns an Rc<AppState>; drop the view to
                // break that cycle before the surface and native window go.
                state.webview.borrow_mut().take();
                state.servo.spin_event_loop();
                event_loop.exit();
                return;
            }
            WindowEvent::RedrawRequested => {
                if let Some(webview) = state.webview.borrow().as_ref() {
                    webview.paint();
                    state.rendering_context.present();
                }
            }
            WindowEvent::Resized(size) => {
                if let Some(webview) = state.webview.borrow().as_ref() {
                    webview.resize(size);
                }
            }
            other => {
                if let Some(webview) = state.webview.borrow().as_ref() {
                    state.input.forward(other, webview);
                }
            }
        }
        // WebView methods queue work that Servo must process after delivery.
        state.servo.spin_event_loop();
    }
}

#[derive(Clone)]
struct Waker(winit::event_loop::EventLoopProxy<WakerEvent>);
#[derive(Debug)]
struct WakerEvent;

impl Waker {
    fn new(event_loop: &EventLoop<WakerEvent>) -> Self {
        Self(event_loop.create_proxy())
    }
}

impl embedder_traits::EventLoopWaker for Waker {
    fn clone_box(&self) -> Box<dyn embedder_traits::EventLoopWaker> {
        Box::new(self.clone())
    }

    fn wake(&self) {
        if let Err(error) = self.0.send_event(WakerEvent) {
            warn!(?error, "Failed to wake event loop");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::parse_fixture_url;

    #[test]
    fn accepts_an_explicit_loopback_port() {
        assert!(parse_fixture_url("http://127.0.0.1:8765/").is_ok());
    }

    #[test]
    fn rejects_non_fixture_origins_and_credentials() {
        for url in [
            "https://127.0.0.1:8765/",
            "http://localhost:8765/",
            "http://127.0.0.1/",
            "http://user@127.0.0.1:8765/",
            "http://example.org:8765/",
        ] {
            assert!(parse_fixture_url(url).is_err(), "{url}");
        }
    }
}
