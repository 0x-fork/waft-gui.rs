//! A view's metrics from what UIKit says of its view, as Flutter's `FlutterViewController` sets its
//! viewport metrics (`setViewportMetricsSize`, `setViewportMetricsPaddings`) and its keyboard inset
//! manager the bottom inset: the view's bounds in physical pixels, its safe area as the padding the
//! system's bars and the home indicator take, and the docked keyboard as an inset. In an iPad
//! window the padding also reaches below the window's buttons, and the strip they sit in is the
//! title bar area.

use waft_embedder::{ScreenId, TitleBarArea, ViewConstraints, ViewMetrics, ViewPadding};

/// What UIKit says of a view this turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Geometry {
    /// The view's bounds, in points.
    pub(crate) size: [f64; 2],
    /// Physical pixels per point, the screen's scale.
    pub(crate) scale: f64,
    /// The view's safe area insets, in points: what the status bar, the sensor housing and the
    /// home indicator cover.
    pub(crate) safe_area: ViewPadding,
    /// The safe area kept clear of the view's corners as well, from iOS 26.
    pub(crate) corner_adapted_safe_area: Option<CornerAdaptedSafeArea>,
    /// How much of the view's bottom the docked keyboard covers, in points.
    pub(crate) keyboard_inset: f64,
    /// The screen the view is on.
    pub(crate) screen: Option<ScreenId>,
}

/// A view's safe area kept clear of its corners, in points, in each of the two ways a rectangle
/// can be: narrower, or shorter. In an iPad window the top-left corner holds the window's buttons
/// and every corner is rounded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CornerAdaptedSafeArea {
    /// Clear of the corners by moving in from the sides (`UIViewLayoutRegionAdaptivityAxisHorizontal`).
    pub(crate) horizontal: ViewPadding,
    /// Clear of the corners by moving in from the top and bottom
    /// (`UIViewLayoutRegionAdaptivityAxisVertical`).
    pub(crate) vertical: ViewPadding,
}

impl CornerAdaptedSafeArea {
    /// The strip the window's buttons sit in, in points: as tall as the safe area must move down
    /// to clear them, and kept at each end as much as it must move in from that side. `None` when
    /// nothing at the top needs more than the plain `safe_area`, as in full screen.
    fn title_bar_area(self, safe_area: ViewPadding) -> Option<TitleBarArea> {
        (self.vertical.top > safe_area.top).then_some(TitleBarArea {
            height: self.vertical.top,
            left_inset: self.horizontal.left,
            right_inset: self.horizontal.right,
        })
    }
}

impl Geometry {
    /// The view's metrics: its whole bounds, with Flutter's three paddings of it, the top reaching
    /// below the window's buttons; iOS has no system gesture insets Flutter reports.
    pub(crate) fn metrics(self) -> ViewMetrics {
        let [width, height] = self.size.map(|side| side * self.scale);
        let title_bar_area = self
            .corner_adapted_safe_area
            .and_then(|adapted| adapted.title_bar_area(self.safe_area));
        let safe_area = match title_bar_area {
            Some(area) => ViewPadding {
                top: area.height,
                ..self.safe_area
            },
            None => self.safe_area,
        };
        let view_padding = physical(safe_area, self.scale);
        let view_insets = ViewPadding {
            bottom: self.keyboard_inset * self.scale,
            ..ViewPadding::ZERO
        };
        ViewMetrics {
            physical_size: [width, height],
            physical_constraints: ViewConstraints::tight(width, height),
            device_pixel_ratio: self.scale,
            padding: clear_of(view_padding, view_insets),
            view_padding,
            view_insets,
            system_gesture_insets: ViewPadding::ZERO,
            screen: self.screen,
            title_bar_area: title_bar_area.map(|area| TitleBarArea {
                height: area.height * self.scale,
                left_inset: area.left_inset * self.scale,
                right_inset: area.right_inset * self.scale,
            }),
        }
    }
}

/// `insets` in points as physical pixels at `scale`.
fn physical(insets: ViewPadding, scale: f64) -> ViewPadding {
    ViewPadding {
        left: insets.left * scale,
        top: insets.top * scale,
        right: insets.right * scale,
        bottom: insets.bottom * scale,
    }
}

/// `padding` as dart:ui makes it of the other two (`_buildViewConfiguration`, `hooks.dart`): what
/// of the system's bars the keyboard does not already cover.
fn clear_of(view_padding: ViewPadding, view_insets: ViewPadding) -> ViewPadding {
    ViewPadding {
        left: (view_padding.left - view_insets.left).max(0.0),
        top: (view_padding.top - view_insets.top).max(0.0),
        right: (view_padding.right - view_insets.right).max(0.0),
        bottom: (view_padding.bottom - view_insets.bottom).max(0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An iPhone 16 in portrait: 393 by 852 points at three pixels a point, with the Dynamic
    /// Island's 59 points above and the home indicator's 34 below.
    fn phone() -> Geometry {
        Geometry {
            size: [393.0, 852.0],
            scale: 3.0,
            safe_area: ViewPadding {
                left: 0.0,
                top: 59.0,
                right: 0.0,
                bottom: 34.0,
            },
            keyboard_inset: 0.0,
            screen: None,
            corner_adapted_safe_area: None,
        }
    }

    /// An iPad Pro's window, 981 by 748 points at two pixels a point, as iPadOS 26 reported it:
    /// the window's buttons at the top left, 66 points wide and reaching 53 points down, and the
    /// rounded corners 9.5 points in.
    fn ipad_window() -> Geometry {
        let safe_area = ViewPadding {
            left: 0.0,
            top: 10.0,
            right: 0.0,
            bottom: 10.0,
        };
        Geometry {
            size: [981.0, 748.0],
            scale: 2.0,
            safe_area,
            keyboard_inset: 0.0,
            screen: None,
            corner_adapted_safe_area: Some(CornerAdaptedSafeArea {
                horizontal: ViewPadding {
                    left: 66.0,
                    right: 9.5,
                    ..safe_area
                },
                vertical: ViewPadding {
                    top: 53.0,
                    ..safe_area
                },
            }),
        }
    }

    #[test]
    fn the_bounds_and_safe_area_are_in_physical_pixels() {
        let metrics = phone().metrics();
        assert_eq!(metrics.physical_size, [1179.0, 2556.0]);
        assert_eq!(metrics.device_pixel_ratio, 3.0);
        assert_eq!(metrics.view_padding.top, 177.0);
        assert_eq!(metrics.view_padding.bottom, 102.0);
        assert_eq!(metrics.padding, metrics.view_padding);
        assert_eq!(metrics.view_insets, ViewPadding::ZERO);
    }

    #[test]
    fn the_keyboard_is_an_inset_that_takes_the_bottom_padding_it_covers() {
        let metrics = Geometry {
            keyboard_inset: 336.0,
            ..phone()
        }
        .metrics();
        assert_eq!(metrics.view_insets.bottom, 1008.0);
        assert_eq!(metrics.view_padding.bottom, 102.0);
        assert_eq!(metrics.padding.bottom, 0.0);
        assert_eq!(metrics.padding.top, 177.0);
    }

    #[test]
    fn a_window_reports_the_strip_its_buttons_sit_in() {
        let metrics = ipad_window().metrics();
        assert_eq!(
            metrics.title_bar_area,
            Some(TitleBarArea {
                height: 106.0,
                left_inset: 132.0,
                right_inset: 19.0,
            })
        );
    }

    #[test]
    fn a_window_pads_its_top_below_its_buttons() {
        let metrics = ipad_window().metrics();
        assert_eq!(metrics.view_padding.top, 106.0);
        assert_eq!(metrics.padding.top, 106.0);
        assert_eq!(
            metrics.view_padding.left, 0.0,
            "only the top is padded for the buttons"
        );
        assert_eq!(metrics.view_padding.bottom, 20.0);
    }

    #[test]
    fn full_screen_has_no_title_bar_area() {
        // iPadOS 26 in full screen: the status bar's 32 points, and no buttons below them.
        let safe_area = ViewPadding {
            left: 0.0,
            top: 32.0,
            right: 0.0,
            bottom: 20.0,
        };
        let metrics = Geometry {
            size: [1366.0, 1024.0],
            safe_area,
            corner_adapted_safe_area: Some(CornerAdaptedSafeArea {
                horizontal: ViewPadding {
                    left: 5.5,
                    right: 5.5,
                    ..safe_area
                },
                vertical: safe_area,
            }),
            ..ipad_window()
        }
        .metrics();
        assert_eq!(metrics.title_bar_area, None);
        assert_eq!(metrics.view_padding.top, 64.0);
    }
}
