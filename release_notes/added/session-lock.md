gpui: Lock screens can be written with `App::lock_session`, `App::unlock_session` and
`WindowKind::SessionLock`, which use Wayland's `ext-session-lock-v1`.
