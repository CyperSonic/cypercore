//! Creates the widgets and keeps track of each one.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::{cairo, glib::ControlFlow, ApplicationWindow, Box as GtkBox, Fixed, GestureDrag};

use crate::config::{
    Appearance, DigitalOptions, Placement, Settings, TextSize, Theme, WidgetConfig,
};
use crate::desktop;
use crate::interaction::context_menu::{enable_context_menu, MenuItem};
use crate::interaction::drag::enable_dragging;
use crate::storage;
use crate::templt::clock::view::create_clock_view;
use crate::templt::clock::{ClockInstance, ClockTemplate};

/// One widget that is on screen.
struct ActiveWidget {
    id: u32,
    view: GtkBox,
    // Top-left corner. We store it because GTK applies a move later.
    position: Cell<(f64, f64)>,
    // Kept so the drag gesture can be removed with the widget.
    drag: GestureDrag,
}

pub struct WidgetManager {
    window: ApplicationWindow,
    fixed: Fixed,
    // `RefCell` lets us change these through a shared `Rc`.
    widgets: RefCell<Vec<ActiveWidget>>,
    settings: RefCell<Settings>,
}

impl WidgetManager {
    /// Build every widget listed in the settings.
    pub fn start(window: &ApplicationWindow, fixed: &Fixed, settings: Settings) {
        // `Rc` lets every closure share the one manager.
        let manager = Rc::new(Self {
            window: window.clone(),
            fixed: fixed.clone(),
            widgets: RefCell::new(Vec::new()),
            settings: RefCell::new(settings),
        });

        let configs = manager.settings.borrow().widgets.clone();
        for config in &configs {
            manager.create(config);
        }

        manager.place_when_ready();
    }

    /// Make the view for one widget and connect dragging and its menu.
    fn create(self: &Rc<Self>, config: &WidgetConfig) {
        let clock = ClockInstance::new(config.id, config.template);
        let view = create_clock_view(&clock, config.digital, config.appearance);
        if config.locked {
            view.add_css_class("locked");
        }
        self.fixed.put(&view, 0.0, 0.0);

        let id = config.id;
        let on_grab = self.clone();
        let on_drop = self.clone();

        let drag = enable_dragging(
            &self.fixed,
            &view,
            move || on_grab.grab(id),
            move |x, y| on_drop.dropped(id, x, y),
        );

        let menu = self.clone();
        enable_context_menu(&view, move || menu.menu_items(id));

        self.widgets.borrow_mut().push(ActiveWidget {
            id,
            view,
            position: Cell::new((0.0, 0.0)),
            drag,
        });
    }

    fn menu_items(self: &Rc<Self>, id: u32) -> Vec<MenuItem> {
        let settings = self.settings.borrow();
        let Some(config) = settings.widgets.iter().find(|w| w.id == id) else {
            return Vec::new();
        };
        let locked = config.locked;
        let digital = config.template == ClockTemplate::Digital;
        let options = config.digital;
        let appearance = config.appearance;
        let only_one = settings.widgets.len() == 1;

        let lock = self.clone();
        let style = self.clone();

        let mut items = vec![
            MenuItem {
                label: if locked { "Unlock" } else { "Lock" },
                enabled: true,
                action: Box::new(move || lock.toggle_lock(id)),
            },
            MenuItem {
                label: if digital { "Switch to analog" } else { "Switch to digital" },
                enabled: !locked,
                action: Box::new(move || {
                    style.change(id, |config| {
                        config.template = match config.template {
                            ClockTemplate::Digital => ClockTemplate::Analog,
                            _ => ClockTemplate::Digital,
                        };
                    })
                }),
            },
        ];

        // These two make sense only for the digital face.
        if digital {
            let hours = self.clone();
            let date = self.clone();

            items.push(MenuItem {
                label: if options.hour12 { "Use 24-hour time" } else { "Use 12-hour time" },
                enabled: !locked,
                action: Box::new(move || {
                    hours.change(id, |c| c.digital.hour12 = !c.digital.hour12)
                }),
            });
            items.push(MenuItem {
                label: if options.show_date { "Hide date" } else { "Show date" },
                enabled: !locked,
                action: Box::new(move || {
                    date.change(id, |c| c.digital.show_date = !c.digital.show_date)
                }),
            });
        }

        let theme = self.clone();
        let size = self.clone();

        // Each label says what clicking will give you.
        items.push(MenuItem {
            label: match appearance.theme.next() {
                Theme::Clear => "Use clear theme",
                Theme::Dark => "Use dark theme",
                Theme::Light => "Use light theme",
            },
            enabled: !locked,
            action: Box::new(move || {
                theme.change(id, |c| c.appearance.theme = c.appearance.theme.next())
            }),
        });
        items.push(MenuItem {
            label: match appearance.size.next() {
                TextSize::Small => "Use small size",
                TextSize::Medium => "Use medium size",
                TextSize::Large => "Use large size",
            },
            enabled: !locked,
            action: Box::new(move || {
                size.change(id, |c| c.appearance.size = c.appearance.size.next())
            }),
        });

        let add = self.clone();
        let remove = self.clone();

        items.push(MenuItem {
            label: "Add clock",
            enabled: true,
            action: Box::new(move || add.add_clock(id)),
        });
        items.push(MenuItem {
            label: "Remove",
            // Keep one, otherwise there is nothing left to right-click.
            enabled: !only_one && !locked,
            action: Box::new(move || remove.remove(id)),
        });

        items
    }

    /// Returns whether this widget may be dragged now.
    fn grab(&self, id: u32) -> bool {
        let locked = self
            .settings
            .borrow()
            .widgets
            .iter()
            .any(|w| w.id == id && w.locked);

        if !locked {
            desktop::accept_input_everywhere(&self.window);
        }
        !locked
    }

    fn toggle_lock(&self, id: u32) {
        let mut settings = self.settings.borrow_mut();
        let Some(config) = settings.widgets.iter_mut().find(|w| w.id == id) else {
            return;
        };
        config.locked = !config.locked;

        if let Some(widget) = self.widgets.borrow().iter().find(|w| w.id == id) {
            if config.locked {
                widget.view.add_css_class("locked");
            } else {
                widget.view.remove_css_class("locked");
            }
        }

        Self::save(&settings);
    }

    /// Add a clock a little below and to the right of clock `near`.
    fn add_clock(self: &Rc<Self>, near: u32) {
        let Some((x, y, free_x, free_y)) = self
            .widgets
            .borrow()
            .iter()
            .find(|w| w.id == near)
            .map(|w| {
                let (x, y) = w.position.get();
                let (free_x, free_y) = self.free_space(&w.view);
                (x, y, free_x, free_y)
            })
        else {
            return;
        };

        let x = (x + 40.0).min(free_x.max(0.0));
        let y = (y + 40.0).min(free_y.max(0.0));

        let config = {
            let mut settings = self.settings.borrow_mut();
            let id = settings.widgets.iter().map(|w| w.id).max().unwrap_or(0) + 1;
            let config = WidgetConfig {
                id,
                template: ClockTemplate::Digital,
                locked: false,
                digital: DigitalOptions::default(),
                appearance: Appearance::default(),
                placement: Placement::from_coordinates(x, y, free_x, free_y),
            };
            settings.widgets.push(config.clone());
            Self::save(&settings);
            config
        };

        self.create(&config);

        self.place_when_ready();
    }

    /// New views have no size until GTK lays them out, so wait for that.
    fn place_when_ready(self: &Rc<Self>) {
        let manager = self.clone();
        self.fixed.add_tick_callback(move |_, _| {
            if manager.place_all() {
                ControlFlow::Break
            } else {
                ControlFlow::Continue
            }
        });
    }

    /// Apply `edit` to one widget's settings, save, and rebuild its view.
    fn change(self: &Rc<Self>, id: u32, edit: impl FnOnce(&mut WidgetConfig)) {
        let config = {
            let mut settings = self.settings.borrow_mut();
            let Some(config) = settings.widgets.iter_mut().find(|w| w.id == id) else {
                return;
            };
            edit(config);
            let config = config.clone();
            Self::save(&settings);
            config
        };

        self.detach(id);
        self.create(&config);
        self.place_when_ready();
    }

    /// Take one widget off the screen, leaving its settings alone.
    fn detach(&self, id: u32) {
        let removed = {
            let mut widgets = self.widgets.borrow_mut();
            let Some(index) = widgets.iter().position(|w| w.id == id) else {
                return;
            };
            widgets.remove(index)
        };

        self.fixed.remove_controller(&removed.drag);
        self.fixed.remove(&removed.view);
    }

    fn remove(&self, id: u32) {
        self.detach(id);
        self.update_input_region();

        let mut settings = self.settings.borrow_mut();
        settings.widgets.retain(|w| w.id != id);
        Self::save(&settings);
    }

    fn save(settings: &Settings) {
        if let Err(error) = storage::save(settings) {
            eprintln!("Could not save the settings: {error}");
        }
    }

    /// Returns `false` while GTK does not know the sizes yet.
    fn place_all(&self) -> bool {
        let widgets = self.widgets.borrow();

        // `width()` stays 0 until a widget has been laid out. The bounds
        // would not, because padding and border count even before that.
        let ready = self.fixed.width() > 0
            && widgets.iter().all(|widget| widget.view.width() > 0);

        if !ready {
            return false;
        }

        let settings = self.settings.borrow();

        for widget in widgets.iter() {
            let Some(config) = settings.widgets.iter().find(|c| c.id == widget.id) else {
                continue;
            };

            let (free_x, free_y) = self.free_space(&widget.view);
            let (x, y) = config.placement.coordinates(free_x, free_y);

            self.fixed.move_(&widget.view, x, y);
            widget.position.set((x, y));
        }

        drop(widgets);
        self.update_input_region();
        true
    }

    /// Called after widget `id` is released at (x, y).
    fn dropped(&self, id: u32, x: f64, y: f64) {
        let (free_x, free_y) = {
            let widgets = self.widgets.borrow();
            let Some(widget) = widgets.iter().find(|w| w.id == id) else {
                return;
            };
            widget.position.set((x, y));
            self.free_space(&widget.view)
        };
        self.update_input_region();

        let mut settings = self.settings.borrow_mut();
        if let Some(config) = settings.widgets.iter_mut().find(|c| c.id == id) {
            config.placement = Placement::from_coordinates(x, y, free_x, free_y);
        }
        Self::save(&settings);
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
            .borrow()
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