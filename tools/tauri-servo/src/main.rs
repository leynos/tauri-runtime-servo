//! Tauri Builder harness for one controlled Velocetty browser fixture.

use std::error::Error;

use tauri_servo_runtime_probe::{ServoAttrs, ServoRuntime, parse_loopback_url};

fn main() -> Result<(), Box<dyn Error>> {
    let raw = std::env::args()
        .nth(1)
        .ok_or("Pass exactly one HTTP 127.0.0.1 fixture URL with an explicit port")?;
    if std::env::args().nth(2).is_some() {
        return Err("Pass exactly one fixture URL".into());
    }
    let url = parse_loopback_url(&raw)?;
    let app = tauri::Builder::<ServoRuntime<tauri::EventLoopMessage>>::new()
        .runtime(ServoAttrs)
        .setup(move |app| {
            tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::External(url))
                .title("Velocetty Servo experiment")
                .inner_size(800.0, 600.0)
                .build()?;
            Ok(())
        })
        .build(tauri::generate_context!())?;
    let code = app.run_return(|_, _| {});
    if code != 0 {
        return Err(std::io::Error::other(format!("Servo runtime exited with code {code}")).into());
    }
    Ok(())
}
