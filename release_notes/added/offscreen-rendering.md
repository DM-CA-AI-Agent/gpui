gpui_platform: `offscreen(scale_factor)`, behind the `headless-renderer` feature, runs a headless
app on Linux, FreeBSD and illumos whose windows render into images. Read each frame with
`Window::render_to_image`, for example to draw GPUI views inside a compositor.
