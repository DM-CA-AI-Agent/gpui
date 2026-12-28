//! Locking the session with Wayland's `ext-session-lock-v1`.
//!
//! [`App::lock_session`](crate::App::lock_session) asks the compositor for the
//! lock. Then open one window of [`WindowKind::SessionLock`](crate::WindowKind)
//! on each display, without waiting for [`SessionLockEvent::Locked`], as the
//! compositor may wait for those windows before it sends that.
//!
//! The session is unlocked only by [`App::unlock_session`](crate::App::unlock_session).
//! A process which exits or crashes while holding the lock leaves the session
//! locked, so that nothing is shown by accident.

use thiserror::Error;

/// What the compositor says about a lock that was asked for.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SessionLockEvent {
    /// The session is locked: only lock windows are shown and receive input.
    Locked,
    /// The compositor refused the lock, or has ended it. If this comes without
    /// [`SessionLockEvent::Locked`] before it, something else may hold the lock,
    /// and the lock windows are of no use.
    Finished,
}

/// The platform cannot lock the session.
#[derive(Debug, Error)]
#[error("Session locking is not supported")]
pub struct SessionLockNotSupportedError;
