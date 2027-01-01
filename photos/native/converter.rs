//! macos27-photos --convert FORMAT FILES…, from the menu of Files. A window only if it takes a while, or if something fails.
use gtk::{gio, prelude::*};
use photos::{
    convert,
    formats::{Format, Kind},
};
use std::{
    cell::Cell,
    path::{Path, PathBuf},
    rc::Rc,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};

/// None when what was asked for is the editor.
pub fn asked() -> Option<glib::ExitCode> {
    let mut arguments = std::env::args_os().skip(1);
    if arguments.next()? != "--convert" {
        return None;
    }
    let name = arguments.next().unwrap_or_default();
    let files: Vec<PathBuf> = arguments.map(PathBuf::from).collect();
    let kind = files.first().and_then(|file| {
        let (kind, _) = gio::content_type_guess(Some(file), None::<&[u8]>);
        Kind::of(&gio::content_type_get_mime_type(&kind)?)
    });
    let found = kind.and_then(|kind| {
        let mut all = kind.formats().iter();
        Some((kind, all.find(|f| name.eq_ignore_ascii_case(f.name))?))
    });
    let Some((kind, format)) = found else {
        eprintln!("macos27-photos --convert FORMAT FILES: this format is not for these files.");
        return Some(glib::ExitCode::FAILURE);
    };
    Some(run(kind, format, files))
}

fn say(text: &str) -> &str {
    let language = glib::language_names();
    let language = language.first().map_or("", |l| l.as_str());
    let at = match language.split(['_', '-', '.', '@']).next() {
        Some("es") => 0,
        Some("zh") => 1,
        _ => return text,
    };
    let words = match text {
        "Converting" => ["Convirtiendo", "正在转换"],
        "Cancel" => ["Cancelar", "取消"],
        "Close" => ["Cerrar", "关闭"],
        "Not converted" => ["No se pudo convertir", "无法转换"],
        "ffmpeg is not installed." => ["Falta instalar ffmpeg.", "尚未安装 ffmpeg。"],
        "It has no sound." => ["No tiene sonido.", "没有声音。"],
        "It has no video." => ["No tiene video.", "没有视频。"],
        _ => return text,
    };
    words[at]
}

fn name(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

fn run(kind: Kind, format: &'static Format, files: Vec<PathBuf>) -> glib::ExitCode {
    glib::set_prgname(Some("io.github.eyverode.macos27.Photos"));
    let app = gtk::Application::builder()
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    let bad = Rc::new(Cell::new(false));
    let failed = bad.clone();
    app.connect_activate(move |app| {
        let files = files.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let at = Arc::new(Mutex::new((0., PathBuf::new())));
        let bar = gtk::ProgressBar::builder().hexpand(true).build();
        let label = gtk::Label::builder()
            .halign(gtk::Align::Start)
            .ellipsize(gtk::pango::EllipsizeMode::Middle)
            .wrap(false)
            .build();
        let button = gtk::Button::builder()
            .label(say("Cancel"))
            .halign(gtk::Align::End)
            .build();
        let inside = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(12)
            .margin_top(6)
            .margin_bottom(18)
            .margin_start(20)
            .margin_end(20)
            .build();
        inside.append(&label);
        inside.append(&bar);
        inside.append(&button);
        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .title(say("Converting"))
            .child(&inside)
            .default_width(400)
            .resizable(false)
            .build();
        // The theme leaves these colours to libadwaita, which is not here.
        let style = gtk::CssProvider::new();
        style.load_from_data("window.converting button.text-button { color: inherit; } window.converting headerbar, window.converting headerbar .title { color: inherit; } window.converting progress { background-color: #0a84ff; }");
        window.add_css_class("converting");
        gtk::style_context_add_provider_for_display(
            &gtk::prelude::WidgetExt::display(&window),
            &style,
            gtk::STYLE_PROVIDER_PRIORITY_USER + 1,
        );
        // Closing it is to stop. The window goes when the last file has been taken away.
        let stop = cancel.clone();
        let over = Rc::new(Cell::new(false));
        let ended = over.clone();
        window.connect_close_request(move |_| {
            stop.store(true, Ordering::Relaxed);
            glib::Propagation::from(!ended.get())
        });
        let parent = window.downgrade();
        button.connect_clicked(move |_| {
            if let Some(window) = parent.upgrade() {
                window.close();
            }
        });

        let (tx, rx) = futures_channel::oneshot::channel();
        let (told, stop) = (at.clone(), cancel.clone());
        std::thread::spawn(move || {
            let progress = |part: f64, file: &Path| *told.lock().unwrap() = (part, file.into());
            let _ = tx.send(convert::run(kind, format, &files, &progress, &stop));
        });
        let (view, text) = (bar.clone(), label.clone());
        let shown = window.downgrade();
        let start = std::time::Instant::now();
        let timer = glib::timeout_add_local(Duration::from_millis(100), move || {
            let (part, file) = at.lock().unwrap().clone();
            view.set_fraction(part);
            text.set_text(&format!("{} → {}", name(&file), format.name));
            // Most end before anybody could read it.
            let late = start.elapsed() > Duration::from_millis(600);
            if let Some(window) = shown.upgrade().filter(|w| late && !w.is_visible()) {
                window.present();
            }
            glib::ControlFlow::Continue
        });
        let bad = failed.clone();
        glib::spawn_future_local(async move {
            let results = rx.await.unwrap_or_default();
            timer.remove();
            over.set(true);
            let mut errors = vec![];
            for (file, result) in results {
                let Err(e) = result else { continue };
                let why = match e.to_string().as_str() {
                    "cancelled" => continue,
                    "no-ffmpeg" => say("ffmpeg is not installed.").to_owned(),
                    "no-sound" => say("It has no sound.").to_owned(),
                    "no-video" => say("It has no video.").to_owned(),
                    why => why.chars().take(200).collect(),
                };
                eprintln!("{}: {why}", file.display());
                errors.push(format!("{}: {why}", name(&file)));
            }
            if errors.is_empty() {
                return window.destroy();
            }
            bad.set(true);
            let more = errors.len().saturating_sub(5);
            errors.truncate(5);
            if more > 0 {
                errors.push(format!("+ {more}"));
            }
            window.set_title(Some(say("Not converted")));
            label.set_ellipsize(gtk::pango::EllipsizeMode::None);
            label.set_wrap(true);
            label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
            label.set_max_width_chars(48);
            label.set_xalign(0.);
            label.set_text(&errors.join("\n"));
            bar.set_visible(false);
            button.set_label(say("Close"));
            window.present();
        });
    });
    app.run_with_args::<&str>(&[]);
    if bad.get() {
        glib::ExitCode::FAILURE
    } else {
        glib::ExitCode::SUCCESS
    }
}
