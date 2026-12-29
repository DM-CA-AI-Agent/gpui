//! Locks the session and shows a window on each display. Click to unlock.
//!
//! This is a demonstration only: it asks for no password.

#![cfg_attr(target_family = "wasm", no_main)]

fn run_example() {
    cfg_select! {
        all(any(target_os = "linux", target_os = "freebsd"), feature = "wayland") => example::main(),
        _ => panic!("This example requires the `wayland` feature on Linux or FreeBSD."),
    }
}

#[cfg(not(target_family = "wasm"))]
fn main() {
    run_example();
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    gpui_platform::web_init();
    run_example();
}

#[cfg(all(any(target_os = "linux", target_os = "freebsd"), feature = "wayland"))]
mod example {
    use gpui::{
        App, Context, MouseButton, Window, WindowKind, WindowOptions, black, div, prelude::*,
        session_lock::SessionLockEvent, white,
    };
    use gpui_platform::application;

    struct LockScreen;

    impl Render for LockScreen {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(black())
                .text_color(white())
                .child("Locked. Click to unlock.")
                .on_mouse_down(MouseButton::Left, |_, _, cx| match cx.unlock_session() {
                    Ok(()) => cx.quit(),
                    Err(error) => eprintln!("could not unlock: {error:#}"),
                })
        }
    }

    pub(super) fn main() {
        application().run(|cx: &mut App| {
            let locking = cx.lock_session(|event, cx| {
                eprintln!("session lock: {event:?}");
                if event == SessionLockEvent::Finished {
                    cx.quit();
                }
            });
            if let Err(error) = locking {
                eprintln!("could not lock the session: {error:#}");
                cx.quit();
                return;
            }
            for display in cx.displays() {
                cx.open_window(
                    WindowOptions {
                        titlebar: None,
                        display_id: Some(display.id()),
                        kind: WindowKind::SessionLock,
                        ..Default::default()
                    },
                    |_, cx| cx.new(|_| LockScreen),
                )
                .detach_and_log_err(cx);
            }
        });
    }
}
