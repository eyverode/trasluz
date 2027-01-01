//! What Windows Terminal does and Console does not: tabs with a name and a colour, panes, a command palette, one keyboard for all the panes.
//! Console takes no plugins, but GIO loads modules from GIO_EXTRA_MODULES, which only our launcher sets. This one waits for its windows and
//! adds the rest with the public functions of GTK, libadwaita and VTE. If a part of Console is not as expected, that part does nothing.
mod place;
use gtk::{
    gdk, gio,
    glib::{
        self,
        translate::{from_glib_full, from_glib_none, ToGlibPtr, ToGlibPtrMut},
    },
    prelude::*,
};
use place::Way;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    ffi::{c_char, c_int, c_void, CString},
    ptr,
    rc::Rc,
    sync::Once,
};

type Raw = *mut gtk::ffi::GtkWidget;

// Console is linked with both. Without one of these, the module would not load and Console would open as always.
extern "C" {
    fn adw_alert_dialog_new(heading: *const c_char, body: *const c_char) -> Raw;
    fn adw_alert_dialog_add_response(dialog: Raw, id: *const c_char, label: *const c_char);
    fn adw_alert_dialog_set_response_appearance(dialog: Raw, id: *const c_char, look: c_int);
    fn adw_dialog_present(dialog: Raw, parent: Raw);
    fn adw_tab_view_get_page(view: Raw, child: Raw) -> *mut glib::gobject_ffi::GObject;
    fn adw_tab_view_close_page(view: Raw, page: *mut glib::gobject_ffi::GObject);
    fn adw_tab_view_close_page_finish(
        view: Raw,
        page: *mut glib::gobject_ffi::GObject,
        confirm: glib::ffi::gboolean,
    );
    fn adw_tab_view_close_other_pages(view: Raw, page: *mut glib::gobject_ffi::GObject);
    fn adw_tab_view_close_pages_after(view: Raw, page: *mut glib::gobject_ffi::GObject);
    fn vte_get_user_shell() -> *mut c_char;
    fn vte_pty_get_fd(pty: *mut c_void) -> c_int;
    fn vte_terminal_feed(terminal: Raw, data: *const c_char, length: isize);
    fn vte_terminal_feed_child(terminal: Raw, text: *const c_char, length: isize);
    fn vte_terminal_get_color_background_for_draw(terminal: Raw, colour: *mut gdk::ffi::GdkRGBA);
    fn vte_terminal_get_pty(terminal: Raw) -> *mut c_void;
    fn vte_terminal_set_pty(terminal: Raw, pty: *mut c_void);
    fn vte_terminal_spawn_async(
        terminal: Raw,
        flags: c_int,
        folder: *const c_char,
        command: *mut *mut c_char,
        environment: *mut *mut c_char,
        spawn_flags: c_int,
        setup: *const c_void,
        setup_data: *mut c_void,
        setup_free: *const c_void,
        timeout: c_int,
        cancellable: *mut c_void,
        done: extern "C" fn(Raw, c_int, *const glib::ffi::GError, *mut c_void),
        data: *mut c_void,
    );
    fn vte_terminal_write_contents_sync(
        terminal: Raw,
        stream: *mut gio::ffi::GOutputStream,
        flags: c_int,
        cancellable: *mut c_void,
        error: *mut *mut glib::ffi::GError,
    ) -> glib::ffi::gboolean;
    fn tcgetpgrp(fd: c_int) -> c_int;
    fn tcgetsid(fd: c_int) -> c_int;
}

#[link(name = "gmodule-2.0")]
extern "C" {
    fn g_module_make_resident(module: *mut c_void);
}

/// In English, Spanish and Chinese.
type Words = [&'static str; 3];

fn say(words: Words) -> &'static str {
    let language = glib::language_names()
        .first()
        .map(|name| name.to_string())
        .unwrap_or_default();
    match language.get(..2) {
        Some("es") => words[1],
        Some("zh") => words[2],
        _ => words[0],
    }
}

/// The tags of Finder.
const COLOURS: [(&str, &str, Words); 7] = [
    ("red", "#ff3b30", ["Red", "Rojo", "红色"]),
    ("orange", "#ff9500", ["Orange", "Naranja", "橙色"]),
    ("yellow", "#ffcc00", ["Yellow", "Amarillo", "黄色"]),
    ("green", "#34c759", ["Green", "Verde", "绿色"]),
    ("blue", "#007aff", ["Blue", "Azul", "蓝色"]),
    ("purple", "#af52de", ["Purple", "Morado", "紫色"]),
    ("gray", "#8e8e93", ["Gray", "Gris", "灰色"]),
];

enum Run {
    /// An action that Console has, with its own keys.
    Theirs(&'static str),
    /// Ours. With false the keys go on to the program in the terminal.
    Ours(fn(&gtk::Window) -> bool),
}
use Run::{Ours, Theirs};

struct Command {
    name: Words,
    keys: &'static str,
    run: Run,
}

const fn command(name: Words, keys: &'static str, run: Run) -> Command {
    Command { name, keys, run }
}

const RENAME: Words = ["Rename Tab…", "Renombrar pestaña…", "重命名标签页…"];
const COLOUR: Words = ["Tab Color…", "Color de la pestaña…", "标签页颜色…"];
const DUPLICATE: Words = ["Duplicate Tab", "Duplicar pestaña", "复制标签页"];
const RIGHT: Words = ["Split Right", "Dividir a la derecha", "向右拆分"];
const DOWN: Words = ["Split Down", "Dividir hacia abajo", "向下拆分"];
const OTHERS: Words = [
    "Close Other Tabs",
    "Cerrar las demás pestañas",
    "关闭其他标签页",
];
const AFTER: Words = [
    "Close Tabs After This",
    "Cerrar las pestañas siguientes",
    "关闭之后的标签页",
];

/// The keys are those of Windows Terminal, and the second ones are what a Spanish keyboard sends for the same.
const COMMANDS: [Command; 27] = [
    command(RENAME, "F2", Ours(rename_key)),
    command(COLOUR, "", Ours(colour)),
    command(DUPLICATE, "<Control><Shift>d", Ours(duplicate)),
    command(
        [
            "Reopen Closed Tab",
            "Reabrir pestaña cerrada",
            "重新打开关闭的标签页",
        ],
        "",
        Ours(reopen),
    ),
    command(OTHERS, "", Ours(close_others)),
    command(AFTER, "", Ours(close_after)),
    command(
        ["Split", "Dividir", "拆分"],
        "<Alt><Shift>d",
        Ours(split_auto),
    ),
    command(
        RIGHT,
        "<Alt><Shift>plus|<Alt><Shift>asterisk",
        Ours(split_right),
    ),
    command(
        DOWN,
        "<Alt><Shift>minus|<Alt><Shift>underscore",
        Ours(split_down),
    ),
    command(
        ["Close Pane", "Cerrar panel", "关闭窗格"],
        "<Control><Shift>w",
        Ours(close_active),
    ),
    command(["Zoom Pane", "Ampliar panel", "放大窗格"], "", Ours(zoom)),
    command(
        [
            "Swap Split Direction",
            "Cambiar la orientación de la división",
            "切换拆分方向",
        ],
        "",
        Ours(turn),
    ),
    command(
        [
            "Type in All Panes",
            "Escribir en todos los paneles",
            "向所有窗格输入",
        ],
        "",
        Ours(broadcast),
    ),
    command(
        ["Read-Only Pane", "Panel de solo lectura", "只读窗格"],
        "",
        Ours(read_only),
    ),
    command(
        ["Clear", "Limpiar", "清屏"],
        "<Control><Shift>k",
        Ours(clear),
    ),
    command(
        ["Save Output…", "Guardar la salida…", "保存输出…"],
        "",
        Ours(save),
    ),
    command(
        ["Command Palette", "Paleta de comandos", "命令面板"],
        "<Control><Shift>p",
        Ours(palette),
    ),
    command(
        ["New Tab", "Pestaña nueva", "新建标签页"],
        "<Control><Shift>t",
        Theirs("win.new-tab"),
    ),
    command(
        ["New Window", "Ventana nueva", "新建窗口"],
        "<Control><Shift>n",
        Theirs("win.new-window"),
    ),
    command(
        [
            "Show All Tabs",
            "Mostrar todas las pestañas",
            "显示所有标签页",
        ],
        "<Control><Shift>o",
        Theirs("win.show-tabs-desktop"),
    ),
    command(
        ["Find…", "Buscar…", "查找…"],
        "<Control><Shift>f",
        Theirs("win.find"),
    ),
    command(
        ["Full Screen", "Pantalla completa", "全屏"],
        "F11",
        Ours(full_screen),
    ),
    command(
        ["Larger Text", "Texto más grande", "放大文字"],
        "<Control>plus",
        Theirs("app.zoom-in"),
    ),
    command(
        ["Smaller Text", "Texto más pequeño", "缩小文字"],
        "<Control>minus",
        Theirs("app.zoom-out"),
    ),
    command(
        ["Actual Size", "Tamaño normal", "实际大小"],
        "<Control>0",
        Theirs("app.zoom-normal"),
    ),
    command(
        ["Keyboard Shortcuts", "Atajos de teclado", "键盘快捷键"],
        "",
        Theirs("app.shortcuts"),
    ),
    command(
        ["Settings…", "Ajustes…", "设置…"],
        "",
        Theirs("win.show-preferences-window"),
    ),
];

/// Programs with a use of their own for F2. In them the name is still changed with a double click.
const USE_F2: [&str; 6] = ["htop", "btop", "mc", "mcedit", "far2l", "dialog"];

#[derive(Default)]
struct Tab {
    name: RefCell<Option<String>>,
    colour: Cell<Option<usize>>,
    /// The terminal that Console made. It cannot leave the tab, so when its shell ends it only hides.
    first: glib::WeakRef<gtk::Widget>,
    ended: Cell<bool>,
    zoomed: Cell<bool>,
    broadcast: Cell<bool>,
    /// What Console had decided about closing the tab when its shell ends.
    close_on_quit: Cell<Option<bool>>,
}

/// A tab that was closed, to open it again.
struct Closed {
    folder: Option<String>,
    name: Option<String>,
    colour: Option<usize>,
    /// Alive if the tab only went to another window.
    tab: glib::WeakRef<gtk::Widget>,
}

thread_local! {
    static TABS: RefCell<HashMap<usize, Rc<Tab>>> = RefCell::default();
    static CLOSED: RefCell<Vec<Closed>> = RefCell::default();
    /// The name and colour of the next tab.
    static NEXT: RefCell<Option<(Option<String>, Option<usize>)>> = RefCell::default();
    static SENDING: Cell<bool> = const { Cell::new(false) };
    static SURE: Cell<bool> = const { Cell::new(false) };
}

// ---- Console, looked at with care: its next version may not have what this one has.

fn get<T: for<'a> glib::value::FromValue<'a> + 'static>(
    object: &impl IsA<glib::Object>,
    name: &str,
) -> Option<T> {
    let pspec = object.find_property(name)?;
    pspec
        .flags()
        .contains(glib::ParamFlags::READABLE)
        .then(|| object.property_value(name).get::<T>().ok())
        .flatten()
}

fn put(object: &impl IsA<glib::Object>, name: &str, value: glib::Value) {
    // A terminal goes as a widget: what counts is what it is.
    let kind = match value.get::<Option<glib::Object>>() {
        Ok(Some(object)) => object.type_(),
        _ => value.type_(),
    };
    let fits = object.find_property(name).is_some_and(|pspec| {
        pspec.flags().contains(glib::ParamFlags::WRITABLE) && kind.is_a(pspec.value_type())
    });
    if fits {
        object.set_property_from_value(name, &value);
    }
}

fn is(widget: &gtk::Widget, name: &str) -> bool {
    widget.type_().name() == name
}

fn all(widget: &gtk::Widget, name: &str, into: &mut Vec<gtk::Widget>) {
    if is(widget, name) {
        into.push(widget.clone());
    }
    let mut child = widget.first_child();
    while let Some(widget) = child {
        all(&widget, name, into);
        child = widget.next_sibling();
    }
}

fn every(widget: &impl IsA<gtk::Widget>, name: &str) -> Vec<gtk::Widget> {
    let mut found = Vec::new();
    all(widget.upcast_ref(), name, &mut found);
    found
}

fn above(widget: &gtk::Widget, test: &dyn Fn(&gtk::Widget) -> bool) -> Option<gtk::Widget> {
    let mut at = widget.parent();
    while let Some(widget) = at {
        if test(&widget) {
            return Some(widget);
        }
        at = widget.parent();
    }
    None
}

fn pages(window: &gtk::Window) -> Option<gtk::Widget> {
    every(window, "KgxPages").into_iter().next()
}

fn view(window: &gtk::Window) -> Option<gtk::Widget> {
    get(&pages(window)?, "tab-view")
}

fn current(window: &gtk::Window) -> Option<gtk::Widget> {
    get(&pages(window)?, "active-page")
}

fn tab_of(terminal: &gtk::Widget) -> Option<gtk::Widget> {
    above(terminal, &|widget| is(widget, "KgxSimpleTab"))
}

fn view_of(tab: &gtk::Widget) -> Option<gtk::Widget> {
    above(tab, &|widget| is(widget, "AdwTabView"))
}

fn state(tab: &gtk::Widget) -> Option<Rc<Tab>> {
    TABS.with_borrow(|tabs| tabs.get(&(tab.as_ptr() as usize)).cloned())
}

fn page(view: &gtk::Widget, tab: &gtk::Widget) -> Option<glib::Object> {
    above(tab, &|widget| widget == view)?;
    // SAFETY: the tab is inside that view, so it has a page, which the view owns.
    unsafe { from_glib_none(adw_tab_view_get_page(view.as_ptr(), tab.as_ptr())) }
}

/// The terminal with the keyboard, or the last one that had it.
fn active(tab: &gtk::Widget) -> Option<gtk::Widget> {
    get(tab, "terminal")
}

fn here(window: &gtk::Window) -> Option<(gtk::Widget, gtk::Widget)> {
    let tab = current(window)?;
    let terminal = active(&tab)?;
    Some((tab, terminal))
}

/// The panes of a tab: each terminal inside its scrolled window. Without the one that has ended.
fn panes(tab: &gtk::Widget) -> Vec<gtk::Widget> {
    let ended = state(tab)
        .filter(|state| state.ended.get())
        .and_then(|state| state.first.upgrade());
    let mut found = every(tab, "KgxTerminal");
    found.retain(|terminal| Some(terminal) != ended.as_ref());
    found
}

// ---- Names and colours

fn retitle(tab: &gtk::Widget) {
    let Some(name) = state(tab).and_then(|state| state.name.borrow().clone()) else {
        return;
    };
    if get::<Option<String>>(tab, "tab-title").flatten().as_ref() != Some(&name) {
        put(tab, "tab-title", name.to_value());
    }
}

fn set_name(tab: &gtk::Widget, name: Option<String>) {
    let Some(state) = state(tab) else { return };
    let given = name.is_some();
    state.name.replace(name);
    if given {
        retitle(tab);
    } else if let Some(terminal) = active(tab) {
        let title = get::<Option<String>>(&terminal, "window-title").flatten();
        put(tab, "tab-title", title.to_value());
    }
}

/// The tab in the bar.
fn handle(window: &gtk::Window, tab: &gtk::Widget) -> Option<gtk::Widget> {
    let page = page(&view(window)?, tab)?;
    every(window, "AdwTab").into_iter().find(|handle| {
        get::<Option<glib::Object>>(handle, "page")
            .flatten()
            .as_ref()
            == Some(&page)
    })
}

/// The title of the window, which is all there is with only one tab.
fn heading(window: &gtk::Window) -> Option<gtk::Widget> {
    every(window, "KgxFullscreenBox")
        .first()
        .and_then(|content| every(content, "AdwWindowTitle").into_iter().next())
}

fn paint(window: &gtk::Window) {
    fn wear(widget: &gtk::Widget, colour: Option<usize>) {
        for (at, (name, ..)) in COLOURS.iter().enumerate() {
            let class = format!("macos27-{name}");
            if colour == Some(at) {
                widget.add_css_class(&class);
            } else {
                widget.remove_css_class(&class);
            }
        }
    }
    for tab in every(window, "KgxSimpleTab") {
        if let (Some(handle), Some(state)) = (handle(window, &tab), state(&tab)) {
            wear(&handle, state.colour.get());
        }
    }
    if let Some(heading) = heading(window) {
        // With only one tab, the bar is hidden and the title takes its colour.
        let alone = view(window).and_then(|view| get::<i32>(&view, "n-pages")) == Some(1);
        let colour = current(window).filter(|_| alone);
        wear(&heading, colour.and_then(|tab| state(&tab)?.colour.get()));
    }
}

fn paint_soon(window: &gtk::Window) {
    let window = window.downgrade();
    glib::idle_add_local_once(move || {
        if let Some(window) = window.upgrade() {
            paint(&window);
        }
    });
}

/// Something small on the tab or below it, or on the title when the bar of tabs is hidden.
fn over(
    window: &gtk::Window,
    class: &str,
    inside: &impl IsA<gtk::Widget>,
    below: bool,
) -> Option<(gtk::Popover, i32)> {
    let pages = pages(window)?;
    let tab = current(window)?;
    let place = handle(window, &tab)
        .filter(|handle| handle.is_mapped() && handle.height() > 0)
        .or_else(|| heading(window))?;
    let area = place.compute_bounds(&pages)?;
    let popover = gtk::Popover::builder()
        .child(inside)
        .has_arrow(false)
        .autohide(false)
        .position(gtk::PositionType::Bottom)
        .css_classes([class])
        .build();
    popover.set_parent(&pages);
    let (_, height, ..) = inside.measure(gtk::Orientation::Vertical, -1);
    let top = if below {
        area.y() + area.height() + 4.0
    } else {
        area.y() + (area.height() - height as f32) / 2.0
    };
    popover.set_pointing_to(Some(&gdk::Rectangle::new(
        area.x() as i32,
        top.round() as i32,
        area.width() as i32,
        1,
    )));
    closes(window, &popover);
    Some((popover, area.width() as i32))
}

/// The keyboard returns to the terminal that had it, not to the first pane, and nothing is left behind.
fn closes(window: &gtk::Window, popover: &gtk::Popover) {
    let before = here(window).map(|(_, terminal)| terminal.downgrade());
    popover.connect_closed(move |popover| {
        let (popover, before) = (popover.clone(), before.clone());
        glib::idle_add_local_once(move || {
            popover.unparent();
            if let Some(terminal) = before.and_then(|terminal| terminal.upgrade()) {
                terminal.grab_focus();
            }
        });
    });
}

/// Opens it with the keyboard on `first`, until something else is used. It does not ask the compositor for the keyboard, as "autohide"
/// does: that is refused when the keys are up again before Console asks, and GTK then keeps the keyboard in a popover that is not seen.
fn open(window: &gtk::Window, popover: &gtk::Popover, first: &impl IsA<gtk::Widget>) {
    fn close(menu: &glib::WeakRef<gtk::Popover>) {
        if let Some(menu) = menu.upgrade().filter(|menu| menu.is_visible()) {
            menu.popdown();
        }
    }
    popover.popup();
    first.grab_focus();
    let menu = popover.downgrade();
    let focus = window.connect_focus_widget_notify(move |window| {
        let inside = menu.upgrade().is_some_and(|menu| {
            gtk::prelude::GtkWindowExt::focus(window).is_some_and(|focus| focus.is_ancestor(&menu))
        });
        if !inside {
            close(&menu);
        }
    });
    let menu = popover.downgrade();
    let active = window.connect_is_active_notify(move |window| {
        if !window.is_active() {
            close(&menu);
        }
    });
    let click = gtk::GestureClick::builder()
        .button(0)
        .propagation_phase(gtk::PropagationPhase::Capture)
        .build();
    let menu = popover.downgrade();
    click.connect_pressed(move |click, _, _, _| {
        let at = click.current_event().and_then(|event| event.surface());
        if at != menu.upgrade().and_then(|menu| NativeExt::surface(&menu)) {
            close(&menu);
        }
    });
    window.add_controller(click.clone());
    let left = Cell::new(Some((focus, active)));
    let window = window.downgrade();
    popover.connect_closed(move |_| {
        if let (Some(window), Some((focus, active))) = (window.upgrade(), left.take()) {
            window.disconnect(focus);
            window.disconnect(active);
            window.remove_controller(&click);
        }
    });
}

fn rename_key(window: &gtk::Window) -> bool {
    let busy = here(window)
        .and_then(|(_, terminal)| running(&terminal))
        .is_some_and(|program| USE_F2.contains(&program.as_str()));
    !busy && rename(window)
}

/// As in Windows Terminal: the name is written on the tab itself. Without a name, the tab has the one of its program again.
fn rename(window: &gtk::Window) -> bool {
    let Some(tab) = current(window) else {
        return false;
    };
    let shown = get::<Option<String>>(&tab, "tab-title")
        .flatten()
        .unwrap_or_default();
    let entry = gtk::Entry::builder()
        .text(&shown)
        .xalign(0.5)
        .hexpand(true)
        .build();
    entry.update_property(&[gtk::accessible::Property::Label(say(RENAME))]);
    let Some((popover, width)) = over(window, "macos27-rename", &entry, false) else {
        return false;
    };
    entry.set_width_request(width.max(180));
    let cancelled = Rc::new(Cell::new(false));
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let escape = cancelled.clone();
    keys.connect_key_pressed(move |_, key, _, _| {
        if key == gdk::Key::Escape {
            escape.set(true);
        }
        glib::Propagation::Proceed
    });
    popover.add_controller(keys);
    let menu = popover.downgrade();
    entry.connect_activate(move |_| {
        if let Some(menu) = menu.upgrade() {
            menu.popdown();
        }
    });
    let written = entry.clone();
    let tab = tab.downgrade();
    popover.connect_closed(move |_| {
        let name = written.text().trim().to_string();
        if let Some(tab) = tab.upgrade().filter(|_| !cancelled.get() && name != shown) {
            set_name(&tab, (!name.is_empty()).then_some(name));
        }
    });
    open(window, &popover, &entry);
    entry.select_region(0, -1);
    true
}

fn colour(window: &gtk::Window) -> bool {
    let Some(state) = current(window).and_then(|tab| state(&tab)) else {
        return false;
    };
    let line = gtk::Box::builder().spacing(8).build();
    let Some((popover, _)) = over(window, "macos27-colours", &line, true) else {
        return false;
    };
    const NONE: Words = ["No Color", "Sin color", "无颜色"];
    let choices = std::iter::once((None, "none", NONE)).chain(
        COLOURS
            .iter()
            .enumerate()
            .map(|(at, (name, _, words))| (Some(at), *name, *words)),
    );
    for (choice, name, words) in choices {
        let button = gtk::Button::builder()
            .css_classes(["macos27-dot", &format!("macos27-{name}")])
            .tooltip_text(say(words))
            .valign(gtk::Align::Center)
            .build();
        button.update_property(&[gtk::accessible::Property::Label(say(words))]);
        if state.colour.get() == choice {
            button.add_css_class("chosen");
        }
        let (state, window, menu) = (state.clone(), window.downgrade(), popover.downgrade());
        button.connect_clicked(move |_| {
            state.colour.set(choice);
            if let Some(window) = window.upgrade() {
                paint(&window);
            }
            if let Some(menu) = menu.upgrade() {
                menu.popdown();
            }
        });
        line.append(&button);
    }
    if let Some(first) = line.first_child() {
        open(window, &popover, &first);
    }
    true
}

fn duplicate(window: &gtk::Window) -> bool {
    let Some(state) = current(window).and_then(|tab| state(&tab)) else {
        return false;
    };
    NEXT.set(Some((state.name.borrow().clone(), state.colour.get())));
    let _ = window.activate_action("win.new-tab", None);
    true
}

fn reopen(_: &gtk::Window) -> bool {
    let last = CLOSED.with_borrow_mut(|closed| {
        closed.retain(|one| one.tab.upgrade().is_none_or(|tab| tab.root().is_none()));
        closed.pop()
    });
    let Some(last) = last else { return true };
    // Console opens it in its own window, as it does for any other program.
    let mut order = std::process::Command::new("/usr/bin/kgx");
    order.arg("--tab");
    if let Some(folder) = last.folder {
        order.arg("--working-directory").arg(folder);
    }
    NEXT.set(Some((last.name, last.colour)));
    match order.spawn() {
        // It ends at once, and somebody has to wait for it.
        Ok(mut child) => drop(std::thread::spawn(move || child.wait())),
        Err(_) => NEXT.set(None),
    }
    true
}

fn close_many(
    window: &gtk::Window,
    close: unsafe extern "C" fn(Raw, *mut glib::gobject_ffi::GObject),
) -> bool {
    if let (Some(view), Some(tab)) = (view(window), current(window)) {
        if let Some(page) = page(&view, &tab) {
            // SAFETY: a page of that view.
            unsafe { close(view.as_ptr(), page.as_ptr()) };
        }
    }
    true
}

fn close_others(window: &gtk::Window) -> bool {
    close_many(window, adw_tab_view_close_other_pages)
}

fn close_after(window: &gtk::Window) -> bool {
    close_many(window, adw_tab_view_close_pages_after)
}

// ---- Panes

/// The process that has the keyboard of a terminal, and the shell of that terminal.
fn processes(terminal: &gtk::Widget) -> Option<(c_int, c_int)> {
    // SAFETY: a live terminal. Its pty may be missing, and then there is nothing in it.
    unsafe {
        let pty = vte_terminal_get_pty(terminal.as_ptr());
        if pty.is_null() {
            return None;
        }
        let fd = vte_pty_get_fd(pty);
        let (front, shell) = (tcgetpgrp(fd), tcgetsid(fd));
        (front > 0 && shell > 0).then_some((front, shell))
    }
}

fn running(terminal: &gtk::Widget) -> Option<String> {
    let (front, _) = processes(terminal)?;
    let name = std::fs::read_to_string(format!("/proc/{front}/comm")).ok()?;
    Some(name.trim().to_string())
}

/// Console asks before closing its own terminal, but it does not know about ours.
fn busy(tab: &gtk::Widget) -> bool {
    let first = state(tab).and_then(|state| state.first.upgrade());
    panes(tab)
        .iter()
        .filter(|terminal| Some(*terminal) != first.as_ref())
        .any(|terminal| processes(terminal).is_some_and(|(front, shell)| front != shell))
}

fn ask(parent: &gtk::Widget, answer: impl Fn(bool) + 'static) {
    let text = |words| CString::new(say(words)).unwrap_or_default();
    let heading = text(["Close Panes?", "¿Cerrar los paneles?", "关闭窗格？"]);
    let body = text([
        "Something is still running in one of them, and it will stop.",
        "En uno de ellos sigue algo en marcha, y se detendrá.",
        "其中一个仍有程序在运行，关闭后它将停止。",
    ]);
    let (cancel, close) = (
        text(["Cancel", "Cancelar", "取消"]),
        text(["Close", "Cerrar", "关闭"]),
    );
    // Escape answers "close" by itself, so ours has another name.
    // SAFETY: libadwaita copies the texts, and the dialog lives until it is answered.
    let dialog: gtk::Widget = unsafe {
        let dialog = adw_alert_dialog_new(heading.as_ptr(), body.as_ptr());
        adw_alert_dialog_add_response(dialog, c"cancel".as_ptr(), cancel.as_ptr());
        adw_alert_dialog_add_response(dialog, c"stop".as_ptr(), close.as_ptr());
        adw_alert_dialog_set_response_appearance(dialog, c"stop".as_ptr(), 2); // destructive
        from_glib_none(dialog)
    };
    dialog.connect_local("response", false, move |values| {
        answer(
            values
                .get(1)
                .and_then(|value| value.get::<String>().ok())
                .as_deref()
                == Some("stop"),
        );
        None
    });
    // SAFETY: both are live widgets.
    unsafe { adw_dialog_present(dialog.as_ptr(), parent.as_ptr()) };
}

/// GTK complains if the widget with the keyboard changes of place. Who calls this gives it to a terminal later.
fn let_go(widget: &gtk::Widget) {
    let Some(window) = root(widget) else { return };
    if gtk::prelude::GtkWindowExt::focus(&window).is_some_and(|focus| focus.is_ancestor(widget)) {
        gtk::prelude::GtkWindowExt::set_focus(&window, None::<&gtk::Widget>);
    }
}

/// Puts one widget where another one is.
fn replace(old: &gtk::Widget, new: &gtk::Widget) {
    let_go(old);
    let Some(parent) = old.parent() else { return };
    if let Some(split) = parent.downcast_ref::<gtk::Paned>() {
        let position = split.position();
        if split.start_child().as_ref() == Some(old) {
            split.set_start_child(Some(new));
        } else {
            split.set_end_child(Some(new));
        }
        split.set_position(position);
    } else if let Some(stack) = parent.downcast_ref::<gtk::Stack>() {
        stack.remove(old);
        stack.add_child(new);
        stack.set_visible_child(new);
    }
}

extern "C" fn spawned(terminal: Raw, _: c_int, error: *const glib::ffi::GError, _: *mut c_void) {
    if terminal.is_null() || error.is_null() {
        return;
    }
    // SAFETY: VTE lends the error for this call.
    let error: glib::Error = unsafe { from_glib_none(error) };
    let text = error.message().replace('\n', "\r\n");
    // SAFETY: a live terminal and a text with its length.
    unsafe { vte_terminal_feed(terminal, text.as_ptr().cast(), text.len() as isize) };
}

fn start_shell(terminal: &gtk::Widget, folder: Option<String>) {
    let mut command: Vec<String> = console()
        .map(|settings| {
            settings
                .strv("shell")
                .iter()
                .map(|word| word.to_string())
                .collect()
        })
        .unwrap_or_default();
    if command.is_empty() {
        // SAFETY: it gives a text of ours, or null.
        let shell: Option<String> = unsafe { from_glib_full(vte_get_user_shell()) };
        command.push(shell.unwrap_or_else(|| "/bin/sh".into()));
    }
    let environment = ["TERM=xterm-256color", "TERM_PROGRAM=kgx"].map(String::from);
    let (command, folder) = (command.to_glib_none(), folder.to_glib_none());
    let environment = environment.as_slice().to_glib_none();
    const SEARCH_PATH: c_int = 1 << 2;
    // SAFETY: the signature of the public header of VTE, which copies all of it before returning.
    unsafe {
        vte_terminal_spawn_async(
            terminal.as_ptr(),
            0,
            folder.0,
            command.0,
            environment.0,
            SEARCH_PATH,
            ptr::null(),
            ptr::null_mut(),
            ptr::null(),
            -1,
            ptr::null_mut(),
            spawned,
            ptr::null_mut(),
        );
    }
}

/// The settings of Console.
fn console() -> Option<gio::Settings> {
    gio::SettingsSchemaSource::default()?
        .lookup("org.gnome.Console", true)
        .filter(|schema| schema.has_key("shell") && schema.has_key("always-stop-train"))
        .map(|_| gio::Settings::new("org.gnome.Console"))
}

/// The folder of the program in a terminal.
fn folder(terminal: &gtk::Widget) -> Option<String> {
    get::<Option<gio::File>>(terminal, "path")
        .flatten()
        .and_then(|file| file.path())
        .map(|path| path.to_string_lossy().into_owned())
        .or_else(|| {
            let (front, _) = processes(terminal)?;
            let path = std::fs::read_link(format!("/proc/{front}/cwd")).ok()?;
            Some(path.to_string_lossy().into_owned())
        })
}

fn split(window: &gtk::Window, way: Option<gtk::Orientation>) -> bool {
    let Some((tab, from)) = here(window) else {
        return false;
    };
    unzoom(&tab);
    let (Some(state), Some(old)) = (state(&tab), from.parent()) else {
        return false;
    };
    if !old.is::<gtk::ScrolledWindow>() || panes(&tab).is_empty() {
        return false;
    }
    let (width, height) = (old.width(), old.height());
    let way = way.unwrap_or(if width > height {
        gtk::Orientation::Horizontal
    } else {
        gtk::Orientation::Vertical
    });
    let length = if way == gtk::Orientation::Horizontal {
        width
    } else {
        height
    };
    let Ok(terminal) = glib::Object::with_type(from.type_()).downcast::<gtk::Widget>() else {
        return false;
    };
    for name in ["settings", "cancellable"] {
        if tab.find_property(name).is_some() {
            put(&terminal, name, tab.property_value(name));
        }
    }
    terminal.set_vexpand(true);
    terminal.set_hexpand(true);
    let new = gtk::ScrolledWindow::builder()
        .child(&terminal)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .css_classes(["terminal"])
        .build();
    let split = gtk::Paned::builder()
        .orientation(way)
        .shrink_start_child(false)
        .shrink_end_child(false)
        .css_classes(["macos27-split"])
        .build();
    if state.close_on_quit.get().is_none() {
        // The first shell may end before the others.
        state.close_on_quit.set(get(&tab, "close-on-quit"));
        put(&tab, "close-on-quit", false.to_value());
    }
    replace(&old, split.upcast_ref());
    split.set_start_child(Some(&old));
    split.set_end_child(Some(&new));
    split.set_position(length / 2);
    know(&terminal);
    let shell = terminal.downgrade();
    terminal.connect_local("child-exited", false, move |_| {
        // Not while VTE is telling it.
        let shell = shell.clone();
        glib::idle_add_local_once(move || {
            if let Some(terminal) = shell.upgrade() {
                close_pane(&terminal);
            }
        });
        None
    });
    start_shell(&terminal, folder(&from));
    terminal.grab_focus();
    true
}

fn split_auto(window: &gtk::Window) -> bool {
    split(window, None)
}

fn split_right(window: &gtk::Window) -> bool {
    split(window, Some(gtk::Orientation::Horizontal))
}

fn split_down(window: &gtk::Window) -> bool {
    split(window, Some(gtk::Orientation::Vertical))
}

/// Takes a pane away, and the one beside it fills its place.
fn close_pane(terminal: &gtk::Widget) {
    let (Some(tab), Some(pane)) = (tab_of(terminal), terminal.parent()) else {
        return;
    };
    let Some(state) = state(&tab) else { return };
    unzoom(&tab);
    if state.first.upgrade().as_ref() == Some(terminal) {
        state.ended.set(true);
        pane.set_visible(false);
    } else if let Some(split) = pane.parent().and_downcast::<gtk::Paned>() {
        let beside = if split.start_child().as_ref() == Some(&pane) {
            split.end_child()
        } else {
            split.start_child()
        };
        if active(&tab).as_ref() == Some(terminal) {
            // Console must not keep a terminal that is not there.
            if let Some(first) = state.first.upgrade() {
                put(&tab, "terminal", first.to_value());
            }
        }
        let_go(split.upcast_ref());
        split.set_start_child(None::<&gtk::Widget>);
        split.set_end_child(None::<&gtk::Widget>);
        if let Some(beside) = beside {
            replace(split.upcast_ref(), &beside);
        }
    }
    let left = panes(&tab);
    let Some(next) = left.first() else {
        if let Some(view) = view_of(&tab) {
            if let Some(page) = page(&view, &tab) {
                // SAFETY: a page of that view.
                unsafe { adw_tab_view_close_page(view.as_ptr(), page.as_ptr()) };
            }
        }
        return;
    };
    if left.len() == 1 && !state.ended.get() {
        state.broadcast.set(false);
        if let Some(before) = state.close_on_quit.take() {
            put(&tab, "close-on-quit", before.to_value());
        }
    }
    let has_it = active(&tab).filter(|terminal| left.contains(terminal));
    attend(has_it.as_ref().unwrap_or(next));
    if tab.is_mapped() {
        tab.grab_focus();
    }
}

fn close_active(window: &gtk::Window) -> bool {
    let Some((tab, terminal)) = here(window) else {
        return false;
    };
    if panes(&tab).len() < 2 {
        // With one pane, it is the tab, and Console closes it.
        let _ = window.activate_action("win.close-tab", None);
        return true;
    }
    let ours = state(&tab).is_some_and(|state| state.first.upgrade().as_ref() != Some(&terminal));
    let close = move |terminal: &gtk::Widget| {
        if ours {
            close_pane(terminal);
        } else {
            // Without its pty the shell ends, and Console tells it.
            // SAFETY: a live terminal, which may have none.
            unsafe { vte_terminal_set_pty(terminal.as_ptr(), ptr::null_mut()) };
        }
    };
    if processes(&terminal).is_some_and(|(front, shell)| front != shell) && asks() {
        let pane = terminal.downgrade();
        ask(&terminal, move |yes| {
            if let Some(terminal) = pane.upgrade().filter(|_| yes) {
                close(&terminal);
            }
        });
    } else {
        close(&terminal);
    }
    true
}

fn asks() -> bool {
    console().is_none_or(|settings| !settings.boolean("always-stop-train"))
}

/// Only the active pane, over the others.
fn zoom(window: &gtk::Window) -> bool {
    let Some((tab, terminal)) = here(window) else {
        return true;
    };
    let Some(state) = state(&tab) else {
        return true;
    };
    if state.zoomed.get() || panes(&tab).len() < 2 {
        unzoom(&tab);
        return true;
    }
    state.zoomed.set(true);
    let mut at = terminal.parent();
    while let Some(inside) = at {
        let Some(split) = inside.parent().and_downcast::<gtk::Paned>() else {
            break;
        };
        for child in [split.start_child(), split.end_child()]
            .into_iter()
            .flatten()
        {
            child.set_visible(child == inside);
        }
        at = Some(split.upcast());
    }
    true
}

fn unzoom(tab: &gtk::Widget) {
    let Some(state) = state(tab).filter(|state| state.zoomed.replace(false)) else {
        return;
    };
    let ended = state.first.upgrade().filter(|_| state.ended.get());
    let ended = ended.and_then(|terminal| terminal.parent());
    for split in every(tab, "GtkPaned") {
        let Some(split) = split.downcast_ref::<gtk::Paned>() else {
            continue;
        };
        for child in [split.start_child(), split.end_child()]
            .into_iter()
            .flatten()
        {
            child.set_visible(Some(&child) != ended.as_ref());
        }
    }
}

fn turn(window: &gtk::Window) -> bool {
    let split = here(window)
        .and_then(|(_, terminal)| terminal.parent()?.parent())
        .and_downcast::<gtk::Paned>();
    if let Some(split) = split {
        let (way, length) = match split.orientation() {
            gtk::Orientation::Horizontal => (gtk::Orientation::Vertical, split.height()),
            _ => (gtk::Orientation::Horizontal, split.width()),
        };
        split.set_orientation(way);
        split.set_position(length / 2);
    }
    true
}

fn go(window: &gtk::Window, way: Way) -> bool {
    let Some((tab, terminal)) = here(window) else {
        return false;
    };
    let mut others = panes(&tab);
    if others.len() < 2 {
        return false; // the keys are of the program
    }
    others.retain(|other| *other != terminal && other.is_mapped());
    let area = |widget: &gtk::Widget| {
        widget
            .compute_bounds(&tab)
            .map_or((0.0, 0.0, 0.0, 0.0), |area| {
                // The handle and the margins of the text are not a distance.
                (area.x(), area.y(), area.width(), area.height())
            })
    };
    let areas: Vec<_> = others.iter().map(area).collect();
    if let Some(at) = place::beside(area(&terminal), &areas, way) {
        others[at].grab_focus();
    }
    true
}

fn resize(window: &gtk::Window, way: Way) -> bool {
    let Some((tab, terminal)) = here(window) else {
        return false;
    };
    if panes(&tab).len() < 2 {
        return false;
    }
    let wanted = match way {
        Way::Left | Way::Right => gtk::Orientation::Horizontal,
        _ => gtk::Orientation::Vertical,
    };
    let split = above(&terminal, &|widget| {
        widget
            .downcast_ref::<gtk::Paned>()
            .is_some_and(|split| split.orientation() == wanted)
    })
    .and_downcast::<gtk::Paned>();
    if let Some(split) = split {
        let length = if wanted == gtk::Orientation::Horizontal {
            split.width()
        } else {
            split.height()
        };
        let step = (length / 20).max(1);
        let sign = if matches!(way, Way::Left | Way::Up) {
            -1
        } else {
            1
        };
        split.set_position(split.position() + sign * step);
    }
    true
}

fn broadcast(window: &gtk::Window) -> bool {
    if let Some(tab) = current(window) {
        if let Some(state) = state(&tab).filter(|_| panes(&tab).len() > 1) {
            state.broadcast.set(!state.broadcast.get());
            if let Some(terminal) = active(&tab) {
                attend(&terminal);
            }
        }
    }
    true
}

fn read_only(window: &gtk::Window) -> bool {
    if let Some((_, terminal)) = here(window) {
        let writes = get::<bool>(&terminal, "input-enabled").unwrap_or(true);
        put(&terminal, "input-enabled", (!writes).to_value());
    }
    true
}

fn clear(window: &gtk::Window) -> bool {
    if let Some((_, terminal)) = here(window) {
        let wipe = c"\x1b[H\x1b[2J\x1b[3J";
        // The program writes its line again with Ctrl+L.
        let again = c"\x0c";
        // SAFETY: a live terminal, and texts with their length.
        unsafe {
            vte_terminal_feed(
                terminal.as_ptr(),
                wipe.as_ptr(),
                wipe.count_bytes() as isize,
            );
            vte_terminal_feed_child(
                terminal.as_ptr(),
                again.as_ptr(),
                again.count_bytes() as isize,
            );
        }
    }
    true
}

fn save(window: &gtk::Window) -> bool {
    let Some((_, terminal)) = here(window) else {
        return true;
    };
    let chooser = gtk::FileChooserNative::new(
        Some(say(["Save Output", "Guardar la salida", "保存输出"])),
        Some(window),
        gtk::FileChooserAction::Save,
        None,
        None,
    );
    chooser.set_current_name("terminal.txt");
    let kept = RefCell::new(Some(chooser.clone())); // GTK does not keep it while it is open
    chooser.connect_response(move |chooser, response| {
        let file = chooser
            .file()
            .filter(|_| response == gtk::ResponseType::Accept);
        kept.take();
        let Some(file) = file else { return };
        let written = file
            .replace(
                None,
                false,
                gio::FileCreateFlags::NONE,
                gio::Cancellable::NONE,
            )
            .and_then(|stream| {
                let mut error = ptr::null_mut();
                // SAFETY: a live terminal and a live stream. VTE fills in the error, which is then ours.
                unsafe {
                    let stream: &gio::OutputStream = stream.upcast_ref();
                    vte_terminal_write_contents_sync(
                        terminal.as_ptr(),
                        stream.as_ptr(),
                        0,
                        ptr::null_mut(),
                        &mut error,
                    );
                    if !error.is_null() {
                        return Err(from_glib_full(error));
                    }
                }
                stream.close(gio::Cancellable::NONE)
            });
        if let Err(error) = written {
            let text = format!("\r\n{}\r\n", error.message());
            // SAFETY: a live terminal and a text with its length.
            unsafe {
                vte_terminal_feed(terminal.as_ptr(), text.as_ptr().cast(), text.len() as isize)
            };
        }
    });
    chooser.show();
    true
}

fn full_screen(window: &gtk::Window) -> bool {
    window.set_fullscreened(!window.is_fullscreen());
    true
}

fn is_light(terminal: &gtk::Widget) -> bool {
    let mut paper = gdk::RGBA::BLACK;
    // SAFETY: a live terminal, and a colour of ours to fill in.
    unsafe {
        vte_terminal_get_color_background_for_draw(terminal.as_ptr(), paper.to_glib_none_mut().0)
    };
    paper.red() + paper.green() + paper.blue() > 1.5
}

/// Console looks for text, takes the title and opens the next tab from this terminal, and the others get dimmer.
fn attend(terminal: &gtk::Widget) {
    let Some(tab) = tab_of(terminal) else { return };
    if active(&tab).as_ref() != Some(terminal) {
        put(&tab, "terminal", terminal.to_value());
    }
    let all = panes(&tab);
    let every_one = state(&tab).is_some_and(|state| state.broadcast.get());
    for pane in &all {
        let Some(around) = pane.parent() else {
            continue;
        };
        let away = all.len() > 1 && pane != terminal && !every_one;
        let light = is_light(pane);
        for (class, wears) in [
            ("macos27-away", away && !light),
            ("macos27-away-light", away && light),
            ("macos27-all", every_one),
        ] {
            if wears {
                around.add_css_class(class);
            } else {
                around.remove_css_class(class);
            }
        }
    }
}

/// What every terminal needs, those of Console and ours.
fn know(terminal: &gtk::Widget) {
    let focus = gtk::EventControllerFocus::new();
    focus.connect_enter(|focus| {
        if let Some(terminal) = focus.widget() {
            attend(&terminal);
        }
    });
    terminal.add_controller(focus);
    terminal.connect_local("commit", false, |values| {
        let from = values.first()?.get::<gtk::Widget>().ok()?;
        let text = values.get(1)?.get::<String>().ok()?;
        let tab = tab_of(&from)?;
        // Without the keyboard, it is an answer of the terminal to its program.
        if SENDING.get() || !from.has_focus() || !state(&tab)?.broadcast.get() {
            return None;
        }
        SENDING.set(true);
        for other in panes(&tab).iter().filter(|other| **other != from) {
            // SAFETY: a live terminal and a text with its length.
            unsafe {
                vte_terminal_feed_child(other.as_ptr(), text.as_ptr().cast(), text.len() as isize)
            };
        }
        SENDING.set(false);
        None
    });
}

// ---- The palette

fn run(window: &gtk::Window, command: &Command) -> bool {
    match command.run {
        Ours(run) => run(window),
        Theirs(action) => {
            let _ = window.activate_action(action, None);
            true
        }
    }
}

fn label_of(keys: &str) -> String {
    keys.split('|')
        .next()
        .and_then(gtk::accelerator_parse)
        .map(|(key, modifiers)| gtk::accelerator_get_label(key, modifiers).to_string())
        .unwrap_or_default()
}

fn palette(window: &gtk::Window) -> bool {
    let Some(pages) = pages(window) else {
        return false;
    };
    let search = gtk::SearchEntry::builder()
        .placeholder_text(say(["Type a command", "Escribe un comando", "输入命令"]))
        .hexpand(true)
        .build();
    let list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::Browse)
        .build();
    for command in &COMMANDS {
        let line = gtk::Box::builder().spacing(12).build();
        let name = gtk::Label::builder()
            .label(say(command.name))
            .xalign(0.0)
            .hexpand(true)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build();
        line.append(&name);
        let keys = gtk::Label::new(Some(&label_of(command.keys)));
        keys.add_css_class("dim-label");
        line.append(&keys);
        list.append(&line);
    }
    let asked = search.clone();
    list.set_filter_func(move |row| {
        let Some(command) = usize::try_from(row.index())
            .ok()
            .and_then(|at| COMMANDS.get(at))
        else {
            return true;
        };
        let name = say(command.name).to_lowercase();
        let wanted = asked.text().to_lowercase();
        wanted.split_whitespace().all(|word| name.contains(word))
    });
    let scroll = gtk::ScrolledWindow::builder()
        .child(&list)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .max_content_height((pages.height() - 90).clamp(120, 360))
        .build();
    let inside = gtk::Box::new(gtk::Orientation::Vertical, 6);
    inside.append(&search);
    inside.append(&scroll);
    inside.set_width_request((pages.width() - 48).clamp(240, 460));
    let popover = gtk::Popover::builder()
        .child(&inside)
        .has_arrow(false)
        .autohide(false)
        .position(gtk::PositionType::Bottom)
        .css_classes(["macos27-palette"])
        .build();
    popover.set_parent(&pages);
    popover.set_pointing_to(Some(&gdk::Rectangle::new(pages.width() / 2, 12, 1, 1)));
    closes(window, &popover);

    fn shown(list: &gtk::ListBox) -> Vec<gtk::ListBoxRow> {
        (0..COMMANDS.len() as i32)
            .filter_map(|at| list.row_at_index(at))
            .filter(|row| row.is_child_visible())
            .collect()
    }
    let first = list.clone();
    // Not "search-changed", which waits a little: whoever types fast and presses Enter would run another command.
    search.connect_changed(move |_| {
        first.invalidate_filter();
        first.select_row(shown(&first).first());
    });
    list.select_row(list.row_at_index(0).as_ref());
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let rows = list.clone();
    keys.connect_key_pressed(move |_, key, _, _| {
        let step = match key {
            gdk::Key::Down => 1,
            gdk::Key::Up => -1,
            _ => return glib::Propagation::Proceed,
        };
        let shown = shown(&rows);
        let at = shown
            .iter()
            .position(|row| row.is_selected())
            .map_or(0, |at| at as i32 + step)
            .clamp(0, (shown.len() as i32 - 1).max(0));
        if let Some(row) = shown.get(at as usize) {
            rows.select_row(Some(row));
            // The list follows the selection, and the keyboard stays in the search.
            if let Some(area) = row.compute_bounds(&rows) {
                if let Some(scroll) = rows.adjustment() {
                    scroll.clamp_page(area.y().into(), (area.y() + area.height()).into());
                }
            }
        }
        glib::Propagation::Stop
    });
    search.add_controller(keys);
    let rows = list.clone();
    search.connect_activate(move |_| {
        if let Some(row) = rows.selected_row().filter(|row| row.is_child_visible()) {
            rows.emit_by_name::<()>("row-activated", &[&row]);
        }
    });
    let menu = popover.downgrade();
    search.connect_stop_search(move |_| {
        if let Some(menu) = menu.upgrade() {
            menu.popdown();
        }
    });
    let (weak, menu) = (window.downgrade(), popover.downgrade());
    list.connect_row_activated(move |_, row| {
        let at = row.index() as usize;
        let window = weak.clone();
        if let Some(menu) = menu.upgrade() {
            menu.popdown();
        }
        // After the palette has given the keyboard back.
        glib::timeout_add_local_once(std::time::Duration::from_millis(60), move || {
            if let (Some(window), Some(command)) = (window.upgrade(), COMMANDS.get(at)) {
                run(&window, command);
            }
        });
    });
    open(window, &popover, &search);
    true
}

// ---- The windows

fn style() {
    let mut css = String::from(
        "popover.macos27-rename > contents { padding: 0; }
        popover.macos27-rename entry { min-height: 28px; margin: 0; border-radius: 10px; }
        popover.macos27-colours > contents { padding: 10px 12px; }
        button.macos27-dot { padding: 0; min-width: 20px; min-height: 20px; border: none; border-radius: 99px; box-shadow: inset 0 0 0 1px alpha(black, 0.12); }
        button.macos27-dot.macos27-none { background: none; box-shadow: inset 0 0 0 2px alpha(currentColor, 0.35); }
        button.macos27-dot.chosen { outline: 2px solid alpha(currentColor, 0.55); outline-offset: 2px; }
        button.macos27-dot:focus-visible { outline: 2px solid @accent_bg_color; outline-offset: 2px; }
        popover.macos27-palette > contents { padding: 10px; }
        popover.macos27-palette list { background: none; }
        popover.macos27-palette row { padding: 7px 10px; border-radius: 8px; transition: none; }
        popover.macos27-palette row:selected { background: @accent_bg_color; color: @accent_fg_color; }
        paned.macos27-split > separator { min-width: 1px; min-height: 1px; background: alpha(currentColor, 0.18); }
        scrolledwindow.terminal.macos27-away { filter: brightness(0.62); }
        scrolledwindow.terminal.macos27-away-light { filter: brightness(0.9); }
        scrolledwindow.terminal.macos27-all { outline: 2px solid @accent_bg_color; outline-offset: -2px; }",
    );
    for (name, colour, _) in COLOURS {
        css += &format!(
            "\nbutton.macos27-dot.macos27-{name} {{ background: {colour}; }}
            tabbar tab.macos27-{name} {{ background: alpha({colour}, 0.3); }}
            tabbar tab.macos27-{name}:hover {{ background: alpha({colour}, 0.42); }}
            tabbar tab.macos27-{name}:selected {{ background: alpha({colour}, 0.62); }}
            tabbar tab.macos27-{name} label {{ color: @window_fg_color; opacity: 1; }}
            windowtitle.macos27-{name} .title {{ background: alpha({colour}, 0.3); padding: 4px 14px; border-radius: 99px; }}"
        );
    }
    let provider = gtk::CssProvider::new();
    provider.load_from_data(&css);
    if let Some(display) = gdk::Display::default() {
        // Over the style of the user, which is the one of macos27.
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_USER + 1,
        );
    }
}

/// A tab that has arrived: a new one, or from another window.
fn welcome(tab: &gtk::Widget) {
    let key = tab.as_ptr() as usize;
    if state(tab).is_some() {
        return;
    }
    let Some(first) = active(tab) else { return };
    let new = Tab::default();
    new.first.set(Some(&first));
    if let Some((name, colour)) = NEXT.take() {
        new.name.replace(name);
        new.colour.set(colour);
    }
    TABS.with_borrow_mut(|tabs| tabs.insert(key, Rc::new(new)));
    tab.connect_destroy(move |_| {
        TABS.with_borrow_mut(|tabs| tabs.remove(&key));
    });
    know(&first);
    retitle(tab);
    tab.connect_notify_local(Some("tab-title"), |tab, _| retitle(tab));
    // After Console, which writes at the bottom that the command has ended.
    tab.connect_local("died", true, |values| {
        let tab = values.first()?.get::<gtk::Widget>().ok()?;
        let state = state(&tab)?;
        state.close_on_quit.get()?;
        for line in every(&tab, "GtkRevealer") {
            if let Some(line) = line.downcast_ref::<gtk::Revealer>() {
                if line
                    .child()
                    .is_some_and(|child| child.has_css_class("exit-info"))
                {
                    line.set_reveal_child(false);
                }
            }
        }
        let first = state.first.upgrade()?;
        glib::idle_add_local_once(move || close_pane(&first));
        None
    });
}

fn tab_at(bar: &gtk::Widget, x: f64, y: f64) -> Option<glib::Object> {
    let mut at = bar.pick(x, y, gtk::PickFlags::DEFAULT);
    while let Some(widget) = at {
        if widget.is::<gtk::Button>() {
            return None; // the one that closes it
        }
        if is(&widget, "AdwTab") {
            return get(&widget, "page");
        }
        at = widget.parent();
    }
    None
}

fn double_click(on: &gtk::Widget, act: impl Fn(&gtk::Widget, f64, f64) -> bool + 'static) {
    let click = gtk::GestureClick::new();
    click.set_propagation_phase(gtk::PropagationPhase::Capture);
    click.connect_pressed(move |click, times, x, y| {
        if times == 2 && click.widget().is_some_and(|widget| act(&widget, x, y)) {
            click.set_state(gtk::EventSequenceState::Claimed); // or the window would grow
        }
    });
    on.add_controller(click);
}

fn root(widget: &gtk::Widget) -> Option<gtk::Window> {
    widget.root().and_downcast()
}

/// The keys work in the terminal before its program gets them.
fn shortcuts(window: &gtk::Window) {
    let keys = gtk::ShortcutController::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let add = |trigger: &str, act: Box<dyn Fn(&gtk::Window) -> bool>| {
        let action = gtk::CallbackAction::new(move |widget, _| {
            let done = widget.downcast_ref::<gtk::Window>().is_some_and(&act);
            if done {
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        });
        let trigger = gtk::ShortcutTrigger::parse_string(trigger);
        keys.add_shortcut(gtk::Shortcut::new(trigger, Some(action)));
    };
    for command in &COMMANDS {
        if let (Ours(act), false) = (&command.run, command.keys.is_empty()) {
            add(command.keys, Box::new(*act));
        }
    }
    for (key, way) in [
        ("Left", Way::Left),
        ("Right", Way::Right),
        ("Up", Way::Up),
        ("Down", Way::Down),
    ] {
        add(
            &format!("<Alt>{key}"),
            Box::new(move |window| go(window, way)),
        );
        add(
            &format!("<Alt><Shift>{key}"),
            Box::new(move |window| resize(window, way)),
        );
    }
    window.add_controller(keys);
}

/// A line of that menu: the name of its action, what it says and what it does.
type Line = (&'static str, Words, fn(&gtk::Window) -> bool);

/// The menu of a tab.
fn menu(window: &gtk::Window, view: &gtk::Widget) {
    let Some(menu) = get::<Option<gio::MenuModel>>(view, "menu-model")
        .flatten()
        .and_downcast::<gio::Menu>()
    else {
        return;
    };
    let actions = gio::SimpleActionGroup::new();
    let chosen: Rc<glib::WeakRef<glib::Object>> = Rc::default();
    let section = |lines: &[Line], at: i32| {
        let section = gio::Menu::new();
        for (name, words, act) in lines {
            section.append(Some(say(*words)), Some(&format!("macos27.{name}")));
            let action = gio::SimpleAction::new(name, None);
            let (window, view, chosen, act) =
                (window.downgrade(), view.downgrade(), chosen.clone(), *act);
            action.connect_activate(move |_, _| {
                if let (Some(view), Some(page)) = (view.upgrade(), chosen.upgrade()) {
                    put(&view, "selected-page", page.to_value());
                }
                // After the menu has gone.
                let window = window.clone();
                glib::timeout_add_local_once(std::time::Duration::from_millis(60), move || {
                    if let Some(window) = window.upgrade() {
                        act(&window);
                    }
                });
            });
            actions.add_action(&action);
        }
        menu.insert_section(at, None, &section);
    };
    section(
        &[
            ("rename", RENAME, rename),
            ("colour", COLOUR, colour),
            ("duplicate", DUPLICATE, duplicate),
        ],
        0,
    );
    section(
        &[("right", RIGHT, split_right), ("down", DOWN, split_down)],
        1,
    );
    section(
        &[
            ("others", OTHERS, close_others),
            ("after", AFTER, close_after),
        ],
        -1,
    );
    window.insert_action_group("macos27", Some(&actions));
    view.connect_local("setup-menu", false, move |values| {
        let page = values.get(1)?.get::<Option<glib::Object>>().ok()?;
        chosen.set(page.as_ref());
        None
    });
}

fn furnish(window: &gtk::Window) {
    const NAME: &str = "macos27-terminal";
    let (Some(pages), Some(view)) = (pages(window), view(window)) else {
        return;
    };
    if pages.widget_name() == NAME {
        return;
    }
    pages.set_widget_name(NAME);
    static STYLE: Once = Once::new();
    STYLE.call_once(style);

    every(window, "KgxSimpleTab").iter().for_each(welcome);
    let on = window.downgrade();
    view.connect_local("page-attached", false, move |values| {
        let tab = get::<gtk::Widget>(&values.get(1)?.get::<glib::Object>().ok()?, "child")?;
        welcome(&tab);
        paint_soon(&on.upgrade()?);
        None
    });
    let on = window.downgrade();
    view.connect_local("page-detached", false, move |values| {
        paint_soon(&on.upgrade()?);
        let tab = get::<gtk::Widget>(&values.get(1)?.get::<glib::Object>().ok()?, "child")?;
        let state = state(&tab)?;
        let closed = Closed {
            folder: active(&tab).as_ref().and_then(folder),
            name: state.name.borrow().clone(),
            colour: state.colour.get(),
            tab: tab.downgrade(),
        };
        CLOSED.with_borrow_mut(|all| {
            all.push(closed);
            if all.len() > 20 {
                all.remove(0);
            }
        });
        None
    });
    view.connect_local("close-page", false, |values| {
        let view = values.first()?.get::<gtk::Widget>().ok()?;
        let page = values.get(1)?.get::<glib::Object>().ok()?;
        let tab = get::<gtk::Widget>(&page, "child")?;
        if !busy(&tab) || !asks() {
            return Some(false.to_value());
        }
        let (on, page) = (view.downgrade(), page.downgrade());
        ask(&view, move |yes| {
            if let (Some(view), Some(page)) = (on.upgrade(), page.upgrade()) {
                // SAFETY: the view waits for this answer about its page.
                unsafe { adw_tab_view_close_page_finish(view.as_ptr(), page.as_ptr(), yes.into()) };
            }
        });
        Some(true.to_value())
    });
    window.connect_close_request(|window| {
        if SURE.take() || !asks() || !every(window, "KgxSimpleTab").iter().any(busy) {
            return glib::Propagation::Proceed;
        }
        let on = window.downgrade();
        ask(window.upcast_ref(), move |yes| {
            if let Some(window) = on.upgrade().filter(|_| yes) {
                SURE.set(true);
                window.close();
                SURE.set(false);
            }
        });
        glib::Propagation::Stop
    });
    let on = window.downgrade();
    pages.connect_notify_local(Some("active-page"), move |_, _| {
        if let Some(window) = on.upgrade() {
            paint_soon(&window);
        }
    });

    for bar in every(window, "AdwTabBar") {
        let view = view.downgrade();
        double_click(&bar, move |bar, x, y| {
            let (Some(view), Some(page)) = (view.upgrade(), tab_at(bar, x, y)) else {
                return false;
            };
            put(&view, "selected-page", page.to_value());
            root(bar).is_some_and(|window| rename(&window))
        });
    }
    if let Some(heading) = heading(window) {
        double_click(&heading, |heading, _, _| {
            root(heading).is_some_and(|window| rename(&window))
        });
    }
    shortcuts(window);
    menu(window, &view);
    paint(window);
}

/// GIO may load this before Console has started GTK: then it looks again, for ten seconds.
fn start(times: u32) {
    // SAFETY: this runs in the main loop of Console, which is the thread of GTK.
    let ready = unsafe { gtk::ffi::gtk_is_initialized() != 0 };
    if !ready {
        if times > 0 {
            glib::timeout_add_once(std::time::Duration::from_millis(20), move || {
                start(times - 1)
            });
        }
        return;
    }
    // SAFETY: it has just been seen.
    unsafe { gtk::set_initialized() };
    let Some(app) = gio::Application::default().and_downcast::<gtk::Application>() else {
        return;
    };
    app.windows().iter().for_each(furnish);
    app.connect_window_added(|_, window| {
        // Console is still making it.
        let window = window.downgrade();
        glib::idle_add_local_once(move || {
            if let Some(window) = window.upgrade() {
                furnish(&window);
            }
        });
    });
}

// GIO closes its modules after asking them what they have, and GTK keeps our functions.
#[no_mangle]
extern "C" fn g_module_check_init(module: *mut c_void) -> *const c_char {
    // SAFETY: GModule supplies its own open handle to this hook.
    unsafe { g_module_make_resident(module) };
    ptr::null()
}

#[no_mangle]
extern "C" fn g_io_module_load(_: *mut c_void) {
    static START: Once = Once::new();
    START.call_once(|| {
        // The programs in the terminal do not need this module.
        std::env::remove_var("GIO_EXTRA_MODULES");
        glib::idle_add_once(|| start(500));
    });
}

#[no_mangle]
extern "C" fn g_io_module_unload(_: *mut c_void) {}
