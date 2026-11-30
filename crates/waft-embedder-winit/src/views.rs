//! Every view the app has, whoever holds it: the one registry of them, which the main loop and the
//! platform share, the numbers the views take, and whether the system gives them surfaces.
//!
//! A view comes, changes and goes as Flutter's embedder API has it, whoever holds it: its holder
//! makes it, and the main loop adds it on the layer its holder gives it, gives it new metrics and
//! removes it (`main_loop/views.rs`). The registry does the view's own part of each: the view draws
//! into its layer, on a surface while the system gives the views theirs, and joins or leaves the
//! app's views. A window's code is one holder, which keeps what is a window's (`windows.rs`); the
//! app is another, for the views it adds on layers of its own, through each view's handle
//! (`platform.rs`), which reaches that view alone.
//!
//! Every call borrows the registry for itself alone and answers copies, so a caller may call the
//! client with what it got, and the client may reach the registry through the platform meanwhile.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

use waft_embedder::{View, ViewId, ViewMetrics};

use crate::os::ViewLayer;
use crate::view::WinitView;

/// Flutter's implicit view's id, which a desktop app has none of: its views are numbered after it.
const IMPLICIT_VIEW: ViewId = ViewId(0);

/// Every view the app has, in the order they came.
pub(crate) struct Views {
    /// By view: views are numbered as they come, so this is the order they came in.
    views: RefCell<BTreeMap<ViewId, Rc<WinitView>>>,
    /// The number the next view takes.
    next_id: Cell<u64>,
    /// Whether the system gives the views surfaces now: from winit's `can_create_surfaces` until
    /// its `destroy_surfaces`.
    surfaces_given: Cell<bool>,
}

impl Default for Views {
    fn default() -> Views {
        Views {
            views: RefCell::default(),
            next_id: Cell::new(IMPLICIT_VIEW.0 + 1),
            surfaces_given: Cell::new(false),
        }
    }
}

impl Views {
    /// The number a view about to be made takes, which no view had before.
    pub(crate) fn take_id(&self) -> ViewId {
        let id = ViewId(self.next_id.get());
        self.next_id.set(id.0 + 1);
        id
    }

    /// `view` draws into `layer` at `metrics` from now on, and is one of the app's views: the
    /// view's own part of Flutter's `AddView`.
    pub(crate) fn add(&self, view: Rc<WinitView>, layer: ViewLayer, metrics: ViewMetrics) {
        self.draw_into(&view, layer, metrics);
        self.insert(view);
    }

    /// The view numbered `id` is the app's no more, and lets go of its layer, while the framework
    /// and the app may still hold it, drawing nowhere: the view's own part of Flutter's
    /// `RemoveView`. Answers whether it was one of them.
    pub(crate) fn remove(&self, id: ViewId) -> bool {
        let Some(view) = self.views.borrow_mut().remove(&id) else {
            return false;
        };
        view.remove();
        true
    }

    /// The system gives the views surfaces, at launch and each time it gives them back: every view
    /// gets one, made from its layer at its next draw, and so does every view added until the
    /// system takes them away.
    pub(crate) fn give_surfaces(&self) {
        self.surfaces_given.set(true);
        for view in self.all() {
            view.give_surface();
        }
    }

    /// The system takes every view's surface away: each view keeps its last scene, owed until it is
    /// given a surface again.
    pub(crate) fn take_surfaces(&self) {
        self.surfaces_given.set(false);
        for view in self.all() {
            view.take_surface();
        }
    }

    /// The view numbered `id`.
    pub(crate) fn get(&self, id: ViewId) -> Option<Rc<WinitView>> {
        self.views.borrow().get(&id).map(Rc::clone)
    }

    /// Every view, in the order they came.
    pub(crate) fn all(&self) -> Vec<Rc<WinitView>> {
        self.views.borrow().values().map(Rc::clone).collect()
    }

    /// `view` draws into `layer` at `metrics`, on a surface at once while the system gives the
    /// views theirs.
    fn draw_into(&self, view: &WinitView, layer: ViewLayer, metrics: ViewMetrics) {
        view.add(layer, metrics);
        if self.surfaces_given.get() {
            view.give_surface();
        }
    }

    fn insert(&self, view: Rc<WinitView>) {
        let id = view.id();
        assert!(
            self.views.borrow_mut().insert(id, view).is_none(),
            "duplicate view id {id:?}"
        );
    }
}
