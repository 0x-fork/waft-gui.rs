//! Which view has the focus: the framework's requests to focus a view, which the event loop
//! honours as Flutter's embedder on each system does, and the system's focus changes, which it
//! reports.
//!
//! The invariant a later editor could break: a view's focus is the keys, never the window's
//! activation. A request moves the keys to the view within what the system lets the app focus,
//! and never takes the foreground from another app; bringing a window forward is
//! `HostWindow::activate`.

use waft_embedder::{ViewFocusDirection, ViewFocusEvent, ViewFocusState, ViewId};
use winit::window::Window;

use crate::os::System;
use crate::os::capabilities::WindowChrome;

/// Gives the keys to `window`, the view's, if `request` asks for the focus (`WindowChrome::focus`);
/// a request to give the focus up is ignored, as Flutter's macOS embedder ignores it, and its
/// framework never sends one. The system's focus event reports the result.
pub(crate) fn focus_window_if_asked(request: &ViewFocusEvent, window: &dyn Window) {
    if request.state == ViewFocusState::Focused {
        System::focus(window);
    }
}

/// The system's focus change of `view`'s window, as the framework hears it: winit reports no
/// direction the focus moved in.
pub(crate) fn focus_changed(view: ViewId, focused: bool) -> ViewFocusEvent {
    ViewFocusEvent {
        view_id: view,
        state: if focused {
            ViewFocusState::Focused
        } else {
            ViewFocusState::Unfocused
        },
        direction: ViewFocusDirection::Undefined,
    }
}
