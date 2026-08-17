use adw::prelude::*;
use gtk::{Align, Orientation, SelectionMode, gio};

use crate::{i18n::gettext, icons};

/// A placeholder application screen shown in the main area.
struct Screen {
    title: String,
    page: gtk::Widget,
    /// Placeholder detail text shown in the right Inspector for this screen.
    inspector_note: String,
}

/// Handful of widgets needed to wire sidebar selection and inspector updates.
struct Ui {
    stack: adw::ViewStack,
    inspector_note: gtk::Label,
    pages: Vec<gtk::Widget>,
    notes: Vec<String>,
}

pub fn build_window(app: &adw::Application) -> adw::ApplicationWindow {
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title(&gettext("Gnome Rusty Starter"))
        .default_width(1180)
        .default_height(780)
        .build();
    window.set_size_request(720, 520);

    let screens: Vec<Screen> = [
        placeholder_screen(
            &gettext("Screen One"),
            &gettext("Select an item in Screen One to inspect its details."),
        ),
        placeholder_screen(
            &gettext("Screen Two"),
            &gettext("Select an item in Screen Two to inspect its details."),
        ),
        placeholder_screen(
            &gettext("Screen Three"),
            &gettext("Select an item in Screen Three to inspect its details."),
        ),
    ]
    .into_iter()
    .collect();

    // --- Right Inspector (inner split sidebar) ---
    let (inspector_toolbar, inspector_note) = build_inspector();
    let inner_split = adw::OverlaySplitView::new();
    inner_split.set_sidebar_position(gtk::PackType::End);
    inner_split.set_min_sidebar_width(300.0);
    inner_split.set_max_sidebar_width(380.0);
    inner_split.set_sidebar_width_fraction(0.30);
    inner_split.set_show_sidebar(true);
    inner_split.set_pin_sidebar(true);
    inner_split.set_sidebar(Some(&inspector_toolbar));

    // --- Main area content (header + ViewStack) ---
    let content_toolbar = adw::ToolbarView::new();
    let content_header = adw::HeaderBar::new();

    let left_toggle = gtk::ToggleButton::builder()
        .icon_name(icons::LEFT_SIDEBAR)
        .tooltip_text(&gettext("Toggle Left Sidebar"))
        .active(true)
        .build();
    content_header.pack_start(&left_toggle);

    let content_title = adw::WindowTitle::new(&gettext("Gnome Rusty Starter"), "");
    content_header.set_title_widget(Some(&content_title));

    let right_toggle = gtk::ToggleButton::builder()
        .icon_name(icons::RIGHT_SIDEBAR)
        .tooltip_text(&gettext("Toggle Inspector"))
        .active(true)
        .build();
    content_header.pack_end(&right_toggle);

    let menu = gio::Menu::new();
    menu.append(Some(&gettext("About")), Some("app.about"));
    menu.append(Some(&gettext("Quit")), Some("app.quit"));
    let menu_button = gtk::MenuButton::builder()
        .icon_name(icons::MAIN_MENU)
        .tooltip_text(&gettext("Main Menu"))
        .primary(true)
        .build();
    menu_button.set_menu_model(Some(&menu));
    content_header.pack_end(&menu_button);

    content_toolbar.add_top_bar(&content_header);

    let stack = adw::ViewStack::new();
    stack.set_vexpand(true);
    stack.set_hhomogeneous(false);
    stack.set_vhomogeneous(false);
    for screen in &screens {
        stack.add_titled(&screen.page, None, &screen.title);
    }
    if let Some(first) = screens.first() {
        stack.set_visible_child(&first.page);
    }
    content_toolbar.set_content(Some(&stack));

    inner_split.set_content(Some(&content_toolbar));

    // --- Left navigation sidebar (outer split sidebar) ---
    let (sidebar_toolbar, sidebar_list) = build_sidebar(&screens);
    let outer_split = adw::OverlaySplitView::new();
    outer_split.set_sidebar_width_fraction(0.24);
    outer_split.set_min_sidebar_width(220.0);
    outer_split.set_max_sidebar_width(290.0);
    outer_split.set_sidebar(Some(&sidebar_toolbar));
    outer_split.set_content(Some(&inner_split));

    // --- Bind toggles to their splits ---
    outer_split
        .bind_property("show-sidebar", &left_toggle, "active")
        .bidirectional()
        .sync_create()
        .build();

    inner_split
        .bind_property("show-sidebar", &right_toggle, "active")
        .bidirectional()
        .sync_create()
        .build();

    window.set_content(Some(&outer_split));

    // --- Sidebar selection switches the visible screen + updates inspector note ---
    let ui = Ui {
        stack,
        inspector_note: inspector_note.clone(),
        pages: screens.iter().map(|s| s.page.clone()).collect(),
        notes: screens.iter().map(|s| s.inspector_note.clone()).collect(),
    };
    sidebar_list.connect_row_selected(move |_, row| {
        let Some(row) = row else {
            return;
        };
        let index = row.index() as usize;
        if let Some(page) = ui.pages.get(index) {
            ui.stack.set_visible_child(page);
        }
        if let Some(note) = ui.notes.get(index) {
            ui.inspector_note.set_label(note);
        }
    });
    if let Some(first_row) = sidebar_list.first_child() {
        if let Some(first_row) = first_row.downcast_ref::<gtk::ListBoxRow>() {
            sidebar_list.select_row(Some(first_row));
        }
    }

    // --- Breakpoints ---
    let narrow = adw::Breakpoint::new(
        adw::BreakpointCondition::parse("max-width: 760sp")
            .expect("valid starter outer breakpoint"),
    );
    let outer_apply = outer_split.clone();
    narrow.connect_apply(move |_| {
        outer_apply.set_collapsed(true);
    });
    let outer_unapply = outer_split.clone();
    narrow.connect_unapply(move |_| {
        outer_unapply.set_collapsed(false);
    });
    window.add_breakpoint(narrow);

    let mid = adw::Breakpoint::new(
        adw::BreakpointCondition::parse("max-width: 1040sp")
            .expect("valid starter inspector breakpoint"),
    );
    let inner_apply = inner_split.clone();
    mid.connect_apply(move |_| {
        inner_apply.set_collapsed(true);
        inner_apply.set_show_sidebar(false);
    });
    let inner_unapply = inner_split.clone();
    let toggle_unapply = right_toggle.clone();
    mid.connect_unapply(move |_| {
        inner_unapply.set_collapsed(false);
        if toggle_unapply.is_sensitive() {
            inner_unapply.set_show_sidebar(true);
        }
    });
    window.add_breakpoint(mid);

    window
}

fn build_inspector() -> (adw::ToolbarView, gtk::Label) {
    let toolbar = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    let title = adw::WindowTitle::new(&gettext("Inspector"), "");
    header.set_title_widget(Some(&title));
    toolbar.add_top_bar(&header);

    let note_label = gtk::Label::builder()
        .label(&gettext("Select an item to inspect its details."))
        .halign(Align::Center)
        .valign(Align::Center)
        .vexpand(true)
        .wrap(true)
        .build();
    note_label.add_css_class("dim-label");

    let inspector_box = gtk::Box::builder()
        .orientation(Orientation::Vertical)
        .halign(Align::Fill)
        .valign(Align::Fill)
        .build();
    inspector_box.append(&note_label);
    toolbar.set_content(Some(&inspector_box));

    (toolbar, note_label)
}

fn build_sidebar(screens: &[Screen]) -> (adw::ToolbarView, gtk::ListBox) {
    let toolbar = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    header.set_show_title(false);
    toolbar.add_top_bar(&header);

    let list = gtk::ListBox::new();
    list.set_selection_mode(SelectionMode::Single);
    list.set_vexpand(true);
    list.add_css_class("navigation-sidebar");

    for screen in screens {
        list.append(&navigation_row(&screen.title));
    }

    let sidebar_box = gtk::Box::new(Orientation::Vertical, 0);
    sidebar_box.append(&list);
    toolbar.set_content(Some(&sidebar_box));

    (toolbar, list)
}

fn navigation_row(title: &str) -> gtk::ListBoxRow {
    let row = gtk::ListBoxRow::new();
    let label = gtk::Label::builder().label(title).xalign(0.0).build();
    label.set_margin_top(10);
    label.set_margin_bottom(10);
    label.set_margin_start(12);
    label.set_margin_end(12);
    row.set_child(Some(&label));
    row
}

fn placeholder_screen(title: &str, inspector_note: &str) -> Screen {
    let page = gtk::Box::builder()
        .orientation(Orientation::Vertical)
        .halign(Align::Fill)
        .valign(Align::Center)
        .spacing(12)
        .build();
    let title_label = gtk::Label::builder().label(title).build();
    title_label.add_css_class("title");
    let hint = gtk::Label::builder()
        .label(&gettext("Replace this placeholder with your application content."))
        .build();
    hint.add_css_class("dim-label");
    page.append(&title_label);
    page.append(&hint);
    Screen {
        title: title.to_string(),
        page: page.upcast(),
        inspector_note: inspector_note.to_string(),
    }
}
