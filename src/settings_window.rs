//! An ordinary window for changing one widget's settings.

use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::{Align, Application, DropDown, Grid, Label, Switch, Window};

use crate::config::{TextSize, Theme, WidgetConfig};
use crate::templt::clock::ClockTemplate;

/// Called with one change to make to the widget's settings.
pub type Apply = Rc<dyn Fn(Box<dyn FnOnce(&mut WidgetConfig)>)>;

// The order of each list matches the order of its names in the drop-down.
const STYLES: [ClockTemplate; 2] = [ClockTemplate::Digital, ClockTemplate::Analog];
const THEMES: [Theme; 3] = [Theme::Clear, Theme::Dark, Theme::Light];
const SIZES: [TextSize; 3] = [TextSize::Small, TextSize::Medium, TextSize::Large];

pub fn build(app: &Application, config: &WidgetConfig, apply: Apply) -> Window {
    let grid = Grid::builder()
        .row_spacing(12)
        .column_spacing(24)
        .margin_top(18)
        .margin_bottom(18)
        .margin_start(18)
        .margin_end(18)
        .build();

    let style = choice(&["Digital", "Analog"], &STYLES, config.template);
    let theme = choice(&["Clear", "Dark", "Light"], &THEMES, config.appearance.theme);
    let size = choice(&["Small", "Medium", "Large"], &SIZES, config.appearance.size);
    let hour12 = switch(config.digital.hour12);
    let date = switch(config.digital.show_date);

    add_row(&grid, 0, "Style", &style);
    add_row(&grid, 1, "Theme", &theme);
    add_row(&grid, 2, "Size", &size);
    add_row(&grid, 3, "12-hour time", &hour12);
    add_row(&grid, 4, "Show date", &date);

    // The last two rows apply only to the digital face.
    let digital = config.template != ClockTemplate::Analog;
    hour12.set_sensitive(digital);
    date.set_sensitive(digital);

    // Signals are connected after the starting values are set,
    // so opening the window does not count as a change.
    let send = apply.clone();
    let (hour12_row, date_row) = (hour12.clone(), date.clone());
    style.connect_selected_notify(move |list| {
        let Some(&template) = STYLES.get(list.selected() as usize) else {
            return;
        };
        let digital = template == ClockTemplate::Digital;
        hour12_row.set_sensitive(digital);
        date_row.set_sensitive(digital);
        send(Box::new(move |c| c.template = template));
    });

    let send = apply.clone();
    theme.connect_selected_notify(move |list| {
        if let Some(&theme) = THEMES.get(list.selected() as usize) {
            send(Box::new(move |c| c.appearance.theme = theme));
        }
    });

    let send = apply.clone();
    size.connect_selected_notify(move |list| {
        if let Some(&size) = SIZES.get(list.selected() as usize) {
            send(Box::new(move |c| c.appearance.size = size));
        }
    });

    let send = apply.clone();
    hour12.connect_active_notify(move |switch| {
        let on = switch.is_active();
        send(Box::new(move |c| c.digital.hour12 = on));
    });

    date.connect_active_notify(move |switch| {
        let on = switch.is_active();
        apply(Box::new(move |c| c.digital.show_date = on));
    });

    Window::builder()
        .application(app)
        .title(format!("Clock {} settings", config.id))
        .resizable(false)
        .child(&grid)
        .build()
}

/// A drop-down with `current` already selected.
fn choice<T: PartialEq>(names: &[&str], values: &[T], current: T) -> DropDown {
    let list = DropDown::from_strings(names);
    let index = values.iter().position(|value| *value == current).unwrap_or(0);
    list.set_selected(index as u32);
    list
}

fn switch(active: bool) -> Switch {
    Switch::builder()
        .active(active)
        .halign(Align::End)
        .valign(Align::Center)
        .build()
}

fn add_row(grid: &Grid, row: i32, name: &str, control: &impl IsA<gtk4::Widget>) {
    let label = Label::builder().label(name).halign(Align::Start).build();
    grid.attach(&label, 0, row, 1, 1);
    grid.attach(control, 1, row, 1, 1);
}