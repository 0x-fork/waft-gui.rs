//! A Windows window the app activates while it waits, hidden, for its view's first frame shows at
//! once and is activated, as Flutter's `activate` restores a window with `SW_RESTORE`: the call
//! acts at once and ends the wait.
//!
//! Its own binary, without the test harness: winit makes one event loop per process. It opens a
//! window for a moment, and needs a desktop session.

#[cfg(target_os = "windows")]
mod support;

#[cfg(target_os = "windows")]
const TEST: &str = "a_window_activated_before_its_first_frame_shows_at_once";

/// Long enough for the window to open, many times over.
#[cfg(target_os = "windows")]
const GIVE_UP_AFTER: std::time::Duration = std::time::Duration::from_secs(10);

#[cfg(target_os = "windows")]
fn main() {
    use waft_embedder_winit::WinitEmbedder;

    support::fail_after(TEST, GIVE_UP_AFTER, || {
        format!("the window was not made within {GIVE_UP_AFTER:?}")
    });
    WinitEmbedder::default().run(client::ActivatedEarlyClient::new);
}

#[cfg(not(target_os = "windows"))]
fn main() {}

#[cfg(target_os = "windows")]
mod client {
    use std::time::Duration;

    use waft_embedder::{
        EmbedderClient, Frame, KeyData, PlatformRef, PointerReport, RequestId, ViewId, WindowRef,
    };

    use crate::TEST;
    use crate::support::{self, win32};

    const TITLE: &str = "activated before its first frame";

    /// Asks for a window and activates it as soon as it is made, before its view has presented a
    /// frame: the window shows and is the active window then and there.
    pub(crate) struct ActivatedEarlyClient {
        platform: PlatformRef,
        requested: Vec<RequestId>,
        windows: Vec<WindowRef>,
    }

    impl ActivatedEarlyClient {
        pub(crate) fn new(platform: PlatformRef) -> ActivatedEarlyClient {
            let request_id = support::request_window(&platform, support::titled(TITLE));
            ActivatedEarlyClient {
                platform,
                requested: vec![request_id],
                windows: Vec::new(),
            }
        }

        /// Activates the window once it is made, and checks it shows and is active.
        fn activate_once_the_window_is_made(&mut self) {
            support::take_opened_windows(&self.platform, &mut self.requested, &mut self.windows);
            let Some(window) = self.windows.first() else {
                return;
            };
            if win32::is_shown(window) {
                support::fail(TEST, "the window showed before its first frame");
            }
            window.activate();
            if !win32::is_shown(window) {
                support::fail(TEST, "an activated window did not show");
            }
            if !win32::is_active(window) {
                support::fail(TEST, "an activated window is not the active window");
            }
            support::pass(TEST);
        }
    }

    impl EmbedderClient for ActivatedEarlyClient {
        fn frame(&mut self, _views: &[ViewId], _frame: Frame) {}

        fn wake(&mut self, _elapsed: Duration) {
            self.activate_once_the_window_is_made();
        }

        fn view_added(&mut self, _id: ViewId) {
            self.activate_once_the_window_is_made();
        }
        fn view_metrics_changed(&mut self, _id: ViewId) {}
        fn view_removed(&mut self, _id: ViewId) {}
        fn pointer_reports(&mut self, _reports: Vec<PointerReport>) {}
        fn key_data(&mut self, _data: KeyData) -> bool {
            false
        }
        fn platform_brightness_changed(&mut self) {}
        fn locales_changed(&mut self) {}
    }
}
