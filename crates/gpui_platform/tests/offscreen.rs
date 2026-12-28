//! `gpui_platform::offscreen` renders windows into images without a display server.
#![cfg(any(target_os = "linux", target_os = "freebsd"))]

use std::{cell::RefCell, rc::Rc, time::Duration};

use gpui::{
    AppContext as _, AsyncApp, Bounds, Context, Point, Render, Rgba, Window, WindowBounds,
    WindowOptions, div, prelude::*, px, rgb, size,
};

struct Fill(Rgba);

impl Render for Fill {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().bg(self.0)
    }
}

/// The size of the image and its first pixel, which is BGRA.
type Frame = ((i32, i32), [u8; 4]);

fn frame(window: &Window) -> anyhow::Result<Frame> {
    let image = window.render_to_image()?;
    let size = (image.size().width.0, image.size().height.0);
    let first = *image
        .pixels()
        .first()
        .ok_or_else(|| anyhow::anyhow!("empty image"))?;
    Ok((size, first))
}

#[test]
fn frames_are_rendered_at_the_scale_factor_and_follow_changes() {
    let frames = Rc::new(RefCell::new(Vec::new()));
    let recorded = frames.clone();

    gpui_platform::offscreen(2.0).run(move |cx| {
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                Point::default(),
                size(px(40.), px(20.)),
            ))),
            ..Default::default()
        };
        let window = cx.open_window(options, |_, cx| cx.new(|_| Fill(rgb(0xff0000))));

        cx.spawn(async move |cx: &mut AsyncApp| {
            let window = window.await.expect("failed to open a window");
            let first = window.update(cx, |_, window, _| frame(window));
            recorded.borrow_mut().push(first);

            window
                .update(cx, |fill, _, cx| {
                    fill.0 = rgb(0x0000ff);
                    cx.notify();
                })
                .ok();
            cx.background_executor()
                .timer(Duration::from_millis(100))
                .await;
            let second = window.update(cx, |_, window, _| frame(window));
            recorded.borrow_mut().push(second);
            cx.update(|cx| cx.quit());
        })
        .detach();
    });

    let frames: Vec<Frame> = frames
        .borrow_mut()
        .drain(..)
        .map(|frame| frame.expect("window closed").expect("frame not rendered"))
        .collect();
    let red = [0, 0, 255, 255];
    let blue = [255, 0, 0, 255];
    assert_eq!(frames, vec![((80, 40), red), ((80, 40), blue)]);
}
