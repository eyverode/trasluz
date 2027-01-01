use formats::{Format, Kind};
use std::ffi::CStr;

#[path = "../photos/native/formats.rs"]
mod formats;

/// "Edit" and "Convert to".
fn labels(language: &str) -> [&'static CStr; 2] {
    match language.split(['_', '-', '.', '@']).next() {
        Some("es") => [c"Editar", c"Convertir a"],
        Some("zh") => [c"编辑", c"转换为"],
        _ => [c"Edit", c"Convert to"],
    }
}

/// What files of these kinds can become: nothing if they are not alike, and not what all of them are already.
fn targets(mimes: &[impl AsRef<str>]) -> Option<(Kind, Vec<&'static Format>)> {
    let kind = Kind::of(mimes.first()?.as_ref())?;
    if mimes.iter().any(|m| Kind::of(m.as_ref()) != Some(kind)) {
        return None;
    }
    let new = |f: &&Format| !mimes.iter().all(|m| f.mimes.contains(&m.as_ref()));
    Some((kind, kind.formats().iter().filter(new).collect()))
}

#[cfg(target_os = "linux")]
pub mod provider {
    use super::{labels, targets, CStr, Kind};
    use crate::{get_file_items, glib, GetItems};
    use glib::{
        ffi::{self, GList, GType},
        gobject_ffi::{self as gobject, GObject, GObjectClass, GTypeInterface},
        prelude::*,
        translate::{from_glib_full, IntoGlibPtr},
    };
    use std::{
        ffi::{c_char, c_int, c_void, CString},
        mem::{size_of, transmute},
        os::unix::ffi::OsStringExt,
        panic::catch_unwind,
        ptr,
        sync::OnceLock,
    };

    const EDITOR: &CStr = c"/usr/local/share/macos27-photos/macos27-photos";

    #[link(name = "gmodule-2.0")]
    extern "C" {
        fn g_module_make_resident(module: *mut c_void);
    }

    // The static GType and GTK callbacks outlive Nautilus' module handle.
    #[no_mangle]
    unsafe extern "C" fn g_module_check_init(module: *mut c_void) -> *const c_char {
        g_module_make_resident(module);
        ptr::null()
    }

    #[repr(C)]
    struct NautilusMenuProviderInterface {
        parent: GTypeInterface,
        get_file_items: Option<GetItems<GList>>,
        get_background_items: Option<GetItems<GObject>>,
    }

    unsafe extern "C" fn init(interface: *mut c_void, _: *mut c_void) {
        let interface = &mut *interface.cast::<NautilusMenuProviderInterface>();
        interface.get_file_items = Some(get_file_items);
        interface.get_background_items = None;
    }

    type GetType = unsafe extern "C" fn() -> GType;
    type FileString = unsafe extern "C" fn(*mut c_void) -> *mut c_char;
    type NewItem = unsafe extern "C" fn(
        *const c_char,
        *const c_char,
        *const c_char,
        *const c_char,
    ) -> *mut GObject;

    type NewMenu = unsafe extern "C" fn() -> *mut GObject;
    type Join = unsafe extern "C" fn(*mut GObject, *mut GObject);

    struct Provider {
        ty: GType,
        mime: FileString,
        uri: FileString,
        new_item: NewItem,
        new_menu: NewMenu,
        append: Join,
        set_submenu: Join,
    }

    static PROVIDER: OnceLock<Option<Provider>> = OnceLock::new();

    pub fn register() {
        // Resolve Nautilus' own symbols without linking a specific libnautilus-extension.
        PROVIDER.get_or_init(|| unsafe {
            macro_rules! symbol {
                ($name:literal, $ty:ty) => {{
                    let address = libc::dlsym(libc::RTLD_DEFAULT, $name.as_ptr());
                    if address.is_null() {
                        return None;
                    }
                    transmute::<*mut c_void, $ty>(address)
                }};
            }
            let interface = symbol!(c"nautilus_menu_provider_get_type", GetType)();
            if interface == 0 {
                return None;
            }
            let mime = symbol!(c"nautilus_file_info_get_mime_type", FileString);
            let uri = symbol!(c"nautilus_file_info_get_uri", FileString);
            let new_item = symbol!(c"nautilus_menu_item_new", NewItem);
            let new_menu = symbol!(c"nautilus_menu_new", NewMenu);
            let append = symbol!(c"nautilus_menu_append_item", Join);
            let set_submenu = symbol!(c"nautilus_menu_item_set_submenu", Join);
            let ty = gobject::g_type_register_static_simple(
                gobject::G_TYPE_OBJECT,
                c"Macos27PhotosMenuProvider".as_ptr(),
                size_of::<GObjectClass>() as u32,
                None,
                size_of::<GObject>() as u32,
                None,
                gobject::G_TYPE_FLAG_NONE,
            );
            if ty == 0 {
                return None;
            }
            let info = gobject::GInterfaceInfo {
                interface_init: Some(init),
                interface_finalize: None,
                interface_data: ptr::null_mut(),
            };
            gobject::g_type_add_interface_static(ty, interface, &info);
            Some(Provider {
                ty,
                mime,
                uri,
                new_item,
                new_menu,
                append,
                set_submenu,
            })
        });
    }

    #[no_mangle]
    unsafe extern "C" fn nautilus_module_list_types(types: *mut *const GType, count: *mut c_int) {
        if let Some(Some(provider)) = PROVIDER.get() {
            *types = &provider.ty;
            *count = 1;
        } else {
            *types = ptr::null();
            *count = 0;
        }
    }

    #[no_mangle]
    extern "C" fn nautilus_module_shutdown() {}

    fn local_path(uri: &str) -> Option<CString> {
        let (path, host) = glib::filename_from_uri(uri).ok()?;
        if host.is_some_and(|h| !h.is_empty() && !h.eq_ignore_ascii_case("localhost")) {
            return None;
        }
        CString::new(path.into_os_string().into_vec()).ok()
    }

    unsafe fn button(
        provider: &Provider,
        name: &CStr,
        text: &CStr,
        does: Vec<CString>,
    ) -> Option<glib::Object> {
        let item: Option<glib::Object> = from_glib_full((provider.new_item)(
            name.as_ptr(),
            text.as_ptr(),
            text.as_ptr(),
            ptr::null(),
        ));
        let item = item?;
        item.connect("activate", false, move |_| {
            // Keep the original filename bytes and inherit Nautilus' environment.
            let mut argv: Vec<_> = does.iter().map(|a| a.as_ptr().cast_mut()).collect();
            argv.push(ptr::null_mut());
            let mut error = ptr::null_mut();
            ffi::g_spawn_async(
                ptr::null(),
                argv.as_mut_ptr(),
                ptr::null_mut(),
                ffi::G_SPAWN_DEFAULT,
                None,
                ptr::null_mut(),
                ptr::null_mut(),
                &mut error,
            );
            if !error.is_null() {
                let error: glib::Error = from_glib_full(error);
                glib::g_warning!("Macos27Photos", "{}", error);
            }
            None
        });
        Some(item)
    }

    unsafe fn found(program: &CStr) -> bool {
        let path = ffi::g_find_program_in_path(program.as_ptr());
        ffi::g_free(path.cast());
        !path.is_null()
    }

    unsafe fn chosen(files: *mut GList) -> Option<Vec<glib::Object>> {
        let provider = PROVIDER.get()?.as_ref()?;
        let (mut mimes, mut paths) = (vec![], vec![]);
        let mut next = files;
        while let Some(file) = next.as_ref() {
            if file.data.is_null() {
                return None;
            }
            // The kind first: most of what is chosen is neither a picture nor a film, and it ends here.
            let mime: Option<glib::GString> = from_glib_full((provider.mime)(file.data));
            let mime = mime?;
            Kind::of(&mime)?;
            mimes.push(mime);
            let uri: Option<glib::GString> = from_glib_full((provider.uri)(file.data));
            paths.push(local_path(&uri?)?);
            next = file.next;
        }
        let (kind, formats) = targets(&mimes)?;
        if ffi::g_file_test(EDITOR.as_ptr(), ffi::G_FILE_TEST_IS_REGULAR) == 0
            || ffi::g_file_test(EDITOR.as_ptr(), ffi::G_FILE_TEST_IS_EXECUTABLE) == 0
        {
            return None;
        }
        let languages = glib::language_names();
        let [edit, convert] = labels(languages.first().map_or("", |l| l.as_str()));
        let mut items = vec![];
        if kind == Kind::Picture && paths.len() == 1 {
            let does = vec![EDITOR.into(), paths[0].clone()];
            items.push(button(provider, c"Macos27Photos::edit", edit, does)?);
        }
        if kind == Kind::Picture || found(c"ffmpeg") {
            let menu: Option<glib::Object> = from_glib_full((provider.new_menu)());
            let menu = menu?;
            for format in formats {
                let text = CString::new(format.name).ok()?;
                let name = CString::new(format!("Macos27Photos::{}", format.name)).ok()?;
                let mut does = vec![EDITOR.into(), c"--convert".into(), text.clone()];
                does.extend(paths.iter().cloned());
                let item = button(provider, &name, &text, does)?;
                (provider.append)(menu.as_ptr(), item.as_ptr());
            }
            let item = button(provider, c"Macos27Photos::convert", convert, vec![])?;
            (provider.set_submenu)(item.as_ptr(), menu.as_ptr());
            items.push(item);
        }
        Some(items)
    }

    pub unsafe fn items(files: *mut GList) -> *mut GList {
        let Ok(Some(items)) = catch_unwind(|| chosen(files)) else {
            return ptr::null_mut();
        };
        // Nautilus owns both the new list and its items. The selection is borrowed.
        items.into_iter().rev().fold(ptr::null_mut(), |list, item| {
            let item: *mut GObject = item.into_glib_ptr();
            ffi::g_list_prepend(list, item.cast())
        })
    }

    #[test]
    fn local_filenames() {
        assert!(local_path("sftp://server/a.jpg").is_none());
        assert!(local_path("file://server/a.jpg").is_none());
        let path = local_path("file:///tmp/a%20%22%27%FF.jpg").unwrap();
        assert_eq!(path.as_bytes(), b"/tmp/a \"'\xff.jpg");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(mimes: &[&str]) -> Vec<&'static str> {
        targets(mimes).map_or(vec![], |t| t.1.iter().map(|f| f.name).collect())
    }

    #[test]
    fn what_they_can_become() {
        assert_eq!(names(&["image/webp"]), ["JPEG", "PNG", "TIFF", "BMP"]);
        assert_eq!(names(&["image/png", "image/jpeg"]).len(), 5);
        assert_eq!(names(&["image/gif"]).len(), 5);
        assert_eq!(names(&["video/x-matroska"]), ["MP4", "MOV", "WebM", "MP3"]);
        assert_eq!(names(&["audio/flac"]), ["MP3", "M4A", "WAV", "OGG"]);
        for none in [&["text/plain"][..], &["image/png", "video/mp4"], &[]] {
            assert!(names(none).is_empty(), "{none:?}");
        }
    }

    #[test]
    fn languages() {
        assert_eq!(labels("es_CO.UTF-8"), [c"Editar", c"Convertir a"]);
        assert_eq!(labels("zh-Hant"), [c"编辑", c"转换为"]);
        for lang in ["C", "en_US", "fr", "est", ""] {
            assert_eq!(labels(lang)[0], c"Edit");
        }
    }
}
