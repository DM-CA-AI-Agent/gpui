gpui: `Window::request_activation_token` asks a Wayland compositor for an `xdg_activation_v1`
token to hand to another application, so that it may take focus. It returns `None` on other
platforms.
