//! A Windows window the app made hidden and then shows becomes visible without taking the focus:
//! `show` is visible only, as Electron's `showInactive` and Chromium's inactive show are, and
//! `activate` is the call that gives the focus.
//!
//! Its own binary, without the test harness: winit makes one event loop per process. It opens a
//! window for a moment, and needs a desktop session.

#[cfg(target_os = "windows")]
mod support;

#[cfg(target_os = "windows")]
const TEST: &str = "a_window_the_app_shows_takes_no_focus";

/// Long enough for the window to open, many times over.
#[cfg(target_os = "windows")]
const GIVE_UP_AFTER: std::time::Duration = std::time::Duration::from_secs(10);

#[cfg(target_os = "windows")]
fn main() {
    use waft_embedder_winit::WinitEmbedder;

    support::fail_after(TEST, GIVE_UP_AFTER, || {
        format!("the window was not made within {GIVE_UP_AFTER:?}")
    });
    WinitEmbedder::default().run(client::ShownClient::new);
}

#[cfg(not(target_os = "windows"))]
fn main() {}

#[cfg(target_os = "windows")]
mod client {
    use std::time::Duration;

    use waft_embedder::{
        EmbedderClient, Frame, KeyData, PlatformRef, PointerReport, RequestId, ViewId,
        WindowConfig, WindowRef,
    };

    use crate::TEST;
    use crate::support::{self, win32};

    const TITLE: &str = "shown without the focus";

    /// Asks for a hidden window and shows it once it is made: it shows, and is not the active
    /// window.
    pub(crate) struct ShownClient {
        platform: PlatformRef,
        requested: Vec<RequestId>,
        windows: Vec<WindowRef>,
    }

    impl ShownClient {
        pub(crate) fn new(platform: PlatformRef) -> ShownClient {
            let config = WindowConfig {
                visible: false,
                ..support::titled(TITLE)
            };
            let request_id = support::request_window(&platform, config);
            ShownClient {
                platform,
                requested: vec![request_id],
                windows: Vec::new(),
            }
        }

        /// Shows the window once it is made, and checks it shows without the focus.
        fn show_once_the_window_is_made(&mut self) {
            support::take_opened_windows(&self.platform, &mut self.requested, &mut self.windows);
            let Some(window) = self.windows.first() else {
                return;
            };
            window.show();
            if !win32::is_shown(window) {
                support::fail(TEST, "a shown window is not visible");
            }
            if win32::is_active(window) {
                support::fail(TEST, "a shown window took the focus");
            }
            support::pass(TEST);
        }
    }

    impl EmbedderClient for ShownClient {
        fn frame(&mut self, _views: &[ViewId], _frame: Frame) {}

        fn wake(&mut self, _elapsed: Duration) {
            self.show_once_the_window_is_made();
        }

        fn view_added(&mut self, _id: ViewId) {
            self.show_once_the_window_is_made();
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
