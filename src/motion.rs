//! How things move: the springs, entrances and stagger of gpui-kinetic, and
//! the durations and entrances Material UI gives its components.
//!
//! Everything gpui-kinetic exports is re-exported here, so
//! `gpui_mui::motion::SNAPPY` and `gpui_kinetic::SNAPPY` are the same item.
//! What is added is Material UI's: the press and exit durations, the entrance
//! of a dialog, menu or toast, and the drawer. Their offsets go through
//! [`crate::scale::px`], so they follow the host's zoom.
//!
//! GPUI cannot scale an element, so the entrances here keep Framer's fade and
//! travel and leave out its scale.
//!
//! A host that sets the motion factor above 1 (`speed::set`) stretches every
//! motion by it. A window capture can then catch an animation half way.

use std::time::Duration;

use gpui_kit::base::motion as kit;
use gpui_kit::{App, Window};

pub use gpui_kinetic::*;

use super::tokens::{curve, duration, easing};
use crate::scale::px;

/// `scaleIn` exit, and the exit of `tabSwitch` and `pageEntrance`.
pub const EXIT: Duration = Duration::from_millis(120);

/// How fast a control takes its pressed look, and lets it go. Not a motion
/// of MUI, whose press is the ripple alone: quick enough to answer the
/// press at once, and slow enough on the way back that a short click shows.
pub const PRESS_IN: Duration = Duration::from_millis(50);
pub const PRESS_OUT: Duration = Duration::from_millis(250);

/// How long a toast stays on screen. Not a motion: the `autoHideDuration` of
/// MUI's Snackbar docs example (`autoHideDuration={6000}`), long enough to read
/// a title and a line under it.
pub const TOAST_HOLD: Duration = Duration::from_millis(6000);

/// The entrances of Material UI's components. Their travel is in design
/// units, turned into pixels at the host's zoom each time one is built.
pub trait EnterPresets {
    /// `scaleIn`, without the scale: a short drop on the bouncy spring.
    fn dialog() -> Self;

    /// A menu under its button. MUI grows a menu out of its anchor
    /// (`Grow/Grow.js`), which is a scale; this is the drop that is left.
    fn menu() -> Self;

    /// A toast in the window's corner. MUI grows a Snackbar in (`Grow/Grow.js`),
    /// which is a scale; this is the short rise that is left.
    fn toast() -> Self;
}

impl EnterPresets for Enter {
    fn dialog() -> Self {
        Self::rise(px(-12.0), BOUNCY)
    }

    fn menu() -> Self {
        Self::rise(px(-8.0), SNAPPY)
    }

    fn toast() -> Self {
        Self::rise(px(16.0), SNAPPY)
    }
}

/// A spring as the policy of `gpui_kit::base::motion::spring`.
pub trait SpringPolicy {
    /// For `gpui_kit::base::motion::spring`, which follows a moving target.
    /// `epsilon` is how close counts as arrived, in the unit of the value.
    /// The spring is stretched by the motion factor.
    fn policy(self, epsilon: f32) -> kit::Spring;
}

impl SpringPolicy for Spring {
    fn policy(self, epsilon: f32) -> kit::Spring {
        kit::Spring::new(scaled(self.response()))
            .with_damping(self.damping_ratio())
            .with_epsilon(epsilon)
    }
}

/// How much of a side pane shows, from 0 (hidden) to 1 (shown), on the way
/// to `open`: MUI's persistent `Drawer`. It enters over `enteringScreen` on
/// `easeOut` and leaves over `leavingScreen` on `sharp` (`Drawer/Drawer.js`,
/// `Slide/Slide.js`). A pane that starts hidden starts at 0, with no motion.
pub fn drawer(
    id: impl Into<kit::TransitionId>,
    open: bool,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let policy = if open {
        kit::Transition::new(scaled(duration::ENTERING_SCREEN)).ease(easing(curve::EASE_OUT))
    } else {
        kit::Transition::new(scaled(duration::LEAVING_SCREEN)).ease(easing(curve::SHARP))
    };
    let target = if open { 1.0 } else { 0.0 };
    kit::transition(id, target, policy, window, cx)
}

/// How far a glide, such as a scroll to a heading, has gone after `elapsed`:
/// from 0 to exactly 1 over MUI's `standard` duration, eased in and out.
pub fn glide(elapsed: Duration) -> f32 {
    gpui_kinetic::glide(elapsed, duration::STANDARD, easing(curve::EASE_IN_OUT))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_glide_eases_out_of_rest_and_lands_in_the_standard_time() {
        let at = |ms: u64| glide(Duration::from_millis(ms));
        assert_eq!(at(0), 0.0);
        assert_eq!(at(300), 1.0);
        assert_eq!(at(1_000), 1.0);
        let samples: Vec<f32> = (0..=30).map(|step| at(step * 10)).collect();
        assert!(samples.windows(2).all(|pair| pair[0] <= pair[1]));
        // It leaves rest slowly: the first tenth of the time covers less
        // than a tenth of the way.
        assert!(at(30) < 0.1);
    }

    #[test]
    fn the_entrances_of_mui_come_from_where_they_were_before() {
        assert_eq!(Enter::dialog().from, (px(0.0), px(-12.0)));
        assert_eq!(Enter::dialog().spring, BOUNCY);
        assert_eq!(Enter::menu().from, (px(0.0), px(-8.0)));
        assert_eq!(Enter::menu().spring, SNAPPY);
        // A toast rises into its corner from below, and stays six seconds.
        assert_eq!(Enter::toast().from, (px(0.0), px(16.0)));
        assert_eq!(Enter::toast().spring, SNAPPY);
        assert_eq!(TOAST_HOLD, Duration::from_secs(6));
    }

    #[test]
    fn an_entrance_ends_in_place_and_fully_visible() {
        for enter in [Enter::dialog(), Enter::menu(), Enter::toast()] {
            let (x, y, opacity) = enter.at(0.0);
            assert_eq!((x, y), enter.from);
            assert_eq!(opacity, 0.0);
            assert_eq!(enter.at(1.0), (px(0.0), px(0.0), 1.0));
        }
    }

    #[test]
    fn the_entrances_follow_the_zoom() {
        let rise = Enter::toast().from.1;
        crate::scale::set_scale(2.0);
        assert_eq!(Enter::toast().from, (px(0.0), rise * 2.0));
        crate::scale::set_scale(1.0);
    }
}
