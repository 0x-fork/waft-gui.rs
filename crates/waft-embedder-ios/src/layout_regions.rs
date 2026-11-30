//! A view's safe area with its corners kept clear, as iPadOS 26 reports it
//! (`-[UIView edgeInsetsForLayoutRegion:]` with
//! `+[UIViewLayoutRegion safeAreaLayoutRegionWithCornerAdaptation:]`): what the window's buttons
//! and its rounded corners take, which the plain safe area leaves out.
//!
//! The bindings have no iOS 26 classes yet, so the class is looked up by name; before iOS 26 it is
//! absent and so is the answer.

// Sending messages the bindings do not declare needs `unsafe`; this module writes it.
#![allow(unsafe_code)]

use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject};
use objc2_ui_kit::{UIEdgeInsets, UIView};
use waft_embedder::ViewPadding;

use crate::metrics::CornerAdaptedSafeArea;

/// `UIViewLayoutRegionAdaptivityAxisHorizontal`.
const HORIZONTAL: usize = 1;
/// `UIViewLayoutRegionAdaptivityAxisVertical`.
const VERTICAL: usize = 2;

/// `view`'s safe area kept clear of its corners in each of the two ways, in points; `None` before
/// iOS 26.
pub(crate) fn corner_adapted_safe_area(view: &UIView) -> Option<CornerAdaptedSafeArea> {
    let region_class = AnyClass::get(c"UIViewLayoutRegion")?;
    let safe_area_adapted = |axis: usize| {
        // SAFETY: an iOS 26 class method taking a `UIViewLayoutRegionAdaptivityAxis`, an
        // `NSUInteger`, and returning a region; the class exists, so the method does.
        let region: Retained<AnyObject> =
            unsafe { msg_send![region_class, safeAreaLayoutRegionWithCornerAdaptation: axis] };
        // SAFETY: an iOS 26 `UIView` method taking a `UIViewLayoutRegion`, on the main thread
        // that `view` is reached from.
        let insets: UIEdgeInsets = unsafe { msg_send![view, edgeInsetsForLayoutRegion: &*region] };
        ViewPadding {
            left: insets.left,
            top: insets.top,
            right: insets.right,
            bottom: insets.bottom,
        }
    };
    Some(CornerAdaptedSafeArea {
        horizontal: safe_area_adapted(HORIZONTAL),
        vertical: safe_area_adapted(VERTICAL),
    })
}
