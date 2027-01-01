//! Creates the widgets and keeps track of each one.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::{cairo, glib::ControlFlow, ApplicationWindow, Box as GtkBox, Fixed};

use crate::config::{Placement, Settings};
use crate::desktop;
use crate::interaction::drag::enable_dragging;
use crate::storage;
use crate::templt::clock::view::create_clock_view;
use crate::templt::clock::ClockInstance;

/// One widget that is on screen.
struct ActiveWidget {
    id: u32,
    view: GtkBox,
    // Top-left corner. We store it because GTK applies a move later.
    position: Cell<(f64, f64)>,
}

pub struct WidgetManager {
    window: ApplicationWindow,
    fixed: Fixed,
    widgets: Vec<ActiveWidget>,
    // `RefCell` lets us change the settings through a shared `Rc`.
    settings: RefCell<Settings>,
}

impl WidgetManager {
    /// Build every widget listed in the settings.
    pub fn start(window: &ApplicationWindow, fixed: &Fixed, settings: Settings) {
        let widgets = settings
            .widgets
            .iter()
            .map(|config| {
                let clock = ClockInstance::new(config.id, config.template);
                let view = create_clock_view(&clock);
                fixed.put(&view, 0.0, 0.0);

                ActiveWidget { id: config.id, view, position: Cell::new((0.0, 0.0)) }
            })
            .collect();

        // `Rc` lets every drag closure share the one manager.
        let manager = Rc::new(Self {
            window: window.clone(),
            fixed: fixed.clone(),
            widgets,
            settings: RefCell::new(settings),
        });

        for (index, widget) in manager.widgets.iter().enumerate() {
            let on_grab = manager.clone();
            let on_drop = manager.clone();

            enable_dragging(
                fixed,
                &widget.view,
                move || desktop::accept_input_everywhere(&on_grab.window),
                move |x, y| on_drop.dropped(index, x, y),
            );
        }

        // Wait for the first layout, then place everything.
        fixed.add_tick_callback(move |_, _| {
            if manager.place_all() {
                ControlFlow::Break
            } else {
                ControlFlow::Continue
            }
        });
    }

    /// Returns `false` while GTK does not know the sizes yet.
    fn place_all(&self) -> bool {
        let ready = self.fixed.width() > 0
            && self.widgets.iter().all(|widget| self.size(&widget.view).0 > 0.0);

        if !ready {
            return false;
        }

        let settings = self.settings.borrow();

        // Both lists were built in the same order.
        for (widget, config) in self.widgets.iter().zip(&settings.widgets) {
            let (free_x, free_y) = self.free_space(&widget.view);
            let (x, y) = config.placement.coordinates(free_x, free_y);

            self.fixed.move_(&widget.view, x, y);
            widget.position.set((x, y));
        }

        self.update_input_region();
        true
    }

    /// Called after widget number `index` is released at (x, y).
    fn dropped(&self, index: usize, x: f64, y: f64) {
        let widget = &self.widgets[index];
        widget.position.set((x, y));
        self.update_input_region();

        let (free_x, free_y) = self.free_space(&widget.view);
        let placement = Placement::from_coordinates(x, y, free_x, free_y);

        let mut settings = self.settings.borrow_mut();
        if let Some(config) = settings.widgets.iter_mut().find(|c| c.id == widget.id) {
            config.placement = placement;
        }

        if let Err(error) = storage::save(&settings) {
            eprintln!("Could not save the settings: {error}");
        }
    }

    /// Width and height, including padding and border.
    fn size(&self, view: &GtkBox) -> (f64, f64) {
        view.compute_bounds(view)
            .map_or((0.0, 0.0), |b| (b.width().into(), b.height().into()))
    }

    /// The screen size minus the widget size.
    fn free_space(&self, view: &GtkBox) -> (f64, f64) {
        let (width, height) = self.size(view);
        (
            f64::from(self.fixed.width()) - width,
            f64::from(self.fixed.height()) - height,
        )
    }

    fn update_input_region(&self) {
        let rects: Vec<cairo::RectangleInt> = self
            .widgets
            .iter()
            .map(|widget| {
                let (x, y) = widget.position.get();
                let (width, height) = self.size(&widget.view);
                cairo::RectangleInt::new(
                    x.floor() as i32,
                    y.floor() as i32,
                    width.ceil() as i32,
                    height.ceil() as i32,
                )
            })
            .collect();

        desktop::set_input_region(&self.window, &rects);
    }
}