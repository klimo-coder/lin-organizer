// Нативный интерфейс Linux на GTK3 (без браузера и локального HTTP-сервера).
#![allow(non_camel_case_types, dead_code)]
use std::ffi::{c_char, c_int, c_void, CString};
use std::ptr;

type GtkWidget = c_void;
type GdkPixbuf = c_void;
type GdkScreen = c_void;
type GtkStyleProvider = c_void;
type GtkCssProvider = c_void;
type GError = c_void;
type gpointer = *mut c_void;
type gulong = u64;
#[repr(C)] struct GList { data: gpointer, prev: *mut GList, next: *mut GList }


const GTK_ORIENTATION_HORIZONTAL: c_int = 0;
const GTK_ORIENTATION_VERTICAL: c_int = 1;
const GTK_WINDOW_TOPLEVEL: c_int = 0;
const GTK_WIN_POS_CENTER: c_int = 1;
const GTK_ICON_SIZE_MENU: c_int = 1;
const GTK_ICON_SIZE_DND: c_int = 5;
const GTK_POLICY_ALWAYS: c_int = 0;
const GTK_POLICY_AUTOMATIC: c_int = 1;
const GTK_POLICY_NEVER: c_int = 2;
const GTK_MESSAGE_QUESTION: u32 = 2;
const GTK_MESSAGE_WARNING: u32 = 1;
const GTK_BUTTONS_YES_NO: u32 = 2;
const GTK_RESPONSE_YES: c_int = -8;
const GTK_STYLE_PROVIDER_PRIORITY_USER: u32 = 800;


use std::sync::OnceLock;
const RTLD_LAZY: c_int = 1;
const RTLD_GLOBAL: c_int = 256;
extern "C" {
    fn dlopen(file: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

struct GtkApi {
    g_object_ref: unsafe extern "C" fn(o: *mut c_void) -> (),
    g_object_unref: unsafe extern "C" fn(o: *mut c_void) -> (),
    g_signal_connect_data: unsafe extern "C" fn(instance: gpointer, signal: *const c_char, handler: *const c_void, data: gpointer, destroy: *const c_void, flags: u32) -> gulong,
    g_strdup: unsafe extern "C" fn(s: *const c_char) -> *mut c_char,
    gdk_pixbuf_loader_close: unsafe extern "C" fn(l: *mut c_void, err: *mut *mut GError) -> c_int,
    gdk_pixbuf_loader_get_pixbuf: unsafe extern "C" fn(l: *mut c_void) -> *mut GdkPixbuf,
    gdk_pixbuf_loader_new_with_type: unsafe extern "C" fn(t: *const c_char, err: *mut *mut GError) -> *mut c_void,
    gdk_pixbuf_loader_write: unsafe extern "C" fn(l: *mut c_void, buf: *const u8, count: usize, err: *mut *mut GError) -> c_int,
    gdk_pixbuf_new_from_file: unsafe extern "C" fn(path: *const c_char, err: *mut *mut GError) -> *mut GdkPixbuf,
    gdk_screen_get_default: unsafe extern "C" fn() -> *mut GdkScreen,
    gtk_box_new: unsafe extern "C" fn(orient: c_int, spacing: c_int) -> *mut GtkWidget,
    gtk_box_pack_start: unsafe extern "C" fn(box_: *mut GtkWidget, child: *mut GtkWidget, expand: c_int, fill: c_int, padding: u32) -> (),
    gtk_button_new: unsafe extern "C" fn() -> *mut GtkWidget,
    gtk_button_new_with_label: unsafe extern "C" fn(label: *const c_char) -> *mut GtkWidget,
    gtk_button_set_label: unsafe extern "C" fn(b: *mut GtkWidget, label: *const c_char) -> (),
    gtk_button_set_always_show_image: unsafe extern "C" fn(b: *mut GtkWidget, show: c_int) -> (),
    gtk_button_set_image: unsafe extern "C" fn(b: *mut GtkWidget, img: *mut GtkWidget) -> (),
    gtk_check_button_new: unsafe extern "C" fn() -> *mut GtkWidget,
    gtk_container_add: unsafe extern "C" fn(c: *mut GtkWidget, child: *mut GtkWidget) -> (),
    gtk_container_get_children: unsafe extern "C" fn(c: *mut GtkWidget) -> *mut GList,
    gtk_css_provider_load_from_data: unsafe extern "C" fn(p: *mut GtkCssProvider, data: *const c_char, len: isize, err: *mut *mut GError) -> c_int,
    gtk_css_provider_new: unsafe extern "C" fn() -> *mut GtkCssProvider,
    gtk_dialog_run: unsafe extern "C" fn(d: *mut GtkWidget) -> c_int,
    gtk_entry_get_text: unsafe extern "C" fn(e: *mut GtkWidget) -> *const c_char,
    gtk_entry_new: unsafe extern "C" fn() -> *mut GtkWidget,
    gtk_entry_set_placeholder_text: unsafe extern "C" fn(e: *mut GtkWidget, t: *const c_char) -> (),
    gtk_entry_set_text: unsafe extern "C" fn(e: *mut GtkWidget, t: *const c_char) -> (),
    gtk_grid_attach: unsafe extern "C" fn(grid: *mut GtkWidget, child: *mut GtkWidget, x: c_int, y: c_int, w: c_int, h: c_int) -> (),
    gtk_grid_new: unsafe extern "C" fn() -> *mut GtkWidget,
    gtk_grid_set_column_spacing: unsafe extern "C" fn(grid: *mut GtkWidget, n: u32) -> (),
    gtk_grid_set_row_spacing: unsafe extern "C" fn(grid: *mut GtkWidget, n: u32) -> (),
    gtk_icon_theme_get_default: unsafe extern "C" fn() -> *mut c_void,
    gtk_icon_theme_has_icon: unsafe extern "C" fn(t: *mut c_void, name: *const c_char) -> c_int,
    gtk_image_new_from_icon_name: unsafe extern "C" fn(name: *const c_char, size: c_int) -> *mut GtkWidget,
    gtk_image_new_from_pixbuf: unsafe extern "C" fn(p: *mut GdkPixbuf) -> *mut GtkWidget,
    gtk_init_check: unsafe extern "C" fn(argc: *mut c_int, argv: *mut *mut *mut c_char) -> c_int,
    gtk_label_new: unsafe extern "C" fn(text: *const c_char) -> *mut GtkWidget,
    gtk_label_set_line_wrap: unsafe extern "C" fn(l: *mut GtkWidget, w: c_int) -> (),
    gtk_label_set_selectable: unsafe extern "C" fn(l: *mut GtkWidget, s: c_int) -> (),
    gtk_label_set_text: unsafe extern "C" fn(l: *mut GtkWidget, text: *const c_char) -> (),
    gtk_label_set_xalign: unsafe extern "C" fn(l: *mut GtkWidget, a: f32) -> (),
    gtk_main: unsafe extern "C" fn() -> (),
    gtk_main_iteration: unsafe extern "C" fn() -> c_int,
    gtk_main_quit: unsafe extern "C" fn() -> (),
    gtk_message_dialog_new: unsafe extern "C" fn(parent: *mut GtkWidget, flags: u32, kind: u32, buttons: u32, msg: *const c_char) -> *mut GtkWidget,
    gtk_notebook_append_page: unsafe extern "C" fn(n: *mut GtkWidget, child: *mut GtkWidget, label: *mut GtkWidget) -> c_int,
    gtk_notebook_new: unsafe extern "C" fn() -> *mut GtkWidget,
    gtk_notebook_set_current_page: unsafe extern "C" fn(n: *mut GtkWidget, page: c_int) -> (),
    gtk_notebook_set_show_tabs: unsafe extern "C" fn(n: *mut GtkWidget, show: c_int) -> (),
    gtk_paned_new: unsafe extern "C" fn(orient: c_int) -> *mut GtkWidget,
    gtk_paned_pack1: unsafe extern "C" fn(p: *mut GtkWidget, c: *mut GtkWidget, resize: c_int, shrink: c_int) -> (),
    gtk_paned_pack2: unsafe extern "C" fn(p: *mut GtkWidget, c: *mut GtkWidget, resize: c_int, shrink: c_int) -> (),
    gtk_progress_bar_new: unsafe extern "C" fn() -> *mut GtkWidget,
    gtk_progress_bar_set_fraction: unsafe extern "C" fn(p: *mut GtkWidget, f: f64) -> (),
    gtk_progress_bar_set_text: unsafe extern "C" fn(p: *mut GtkWidget, t: *const c_char) -> (),
    gtk_scrolled_window_new: unsafe extern "C" fn(h: *mut GtkWidget, v: *mut GtkWidget) -> *mut GtkWidget,
    gtk_scrolled_window_set_policy: unsafe extern "C" fn(s: *mut GtkWidget, h: c_int, v: c_int) -> (),
    gtk_style_context_add_class: unsafe extern "C" fn(ctx: *mut c_void, name: *const c_char) -> (),
    gtk_style_context_add_provider_for_screen: unsafe extern "C" fn(s: *mut GdkScreen, p: *mut GtkStyleProvider, priority: u32) -> (),
    gtk_switch_get_active: unsafe extern "C" fn(s: *mut GtkWidget) -> c_int,
    gtk_switch_new: unsafe extern "C" fn() -> *mut GtkWidget,
    gtk_switch_set_active: unsafe extern "C" fn(s: *mut GtkWidget, a: c_int) -> (),
    gtk_toggle_button_get_active: unsafe extern "C" fn(b: *mut GtkWidget) -> c_int,
    gtk_toggle_button_new: unsafe extern "C" fn() -> *mut GtkWidget,
    gtk_toggle_button_set_active: unsafe extern "C" fn(b: *mut GtkWidget, a: c_int) -> (),
    gtk_widget_destroy: unsafe extern "C" fn(w: *mut GtkWidget) -> (),
    gtk_widget_get_name: unsafe extern "C" fn(w: *mut GtkWidget) -> *const c_char,
    gtk_widget_get_style_context: unsafe extern "C" fn(w: *mut GtkWidget) -> *mut c_void,
    gtk_widget_set_hexpand: unsafe extern "C" fn(w: *mut GtkWidget, e: c_int) -> (),
    gtk_widget_set_margin_bottom: unsafe extern "C" fn(w: *mut GtkWidget, m: c_int) -> (),
    gtk_widget_set_margin_end: unsafe extern "C" fn(w: *mut GtkWidget, m: c_int) -> (),
    gtk_widget_set_margin_start: unsafe extern "C" fn(w: *mut GtkWidget, m: c_int) -> (),
    gtk_widget_set_margin_top: unsafe extern "C" fn(w: *mut GtkWidget, m: c_int) -> (),
    gtk_widget_set_name: unsafe extern "C" fn(w: *mut GtkWidget, name: *const c_char) -> (),
    gtk_widget_set_no_show_all: unsafe extern "C" fn(w: *mut GtkWidget, no: c_int) -> (),
    gtk_widget_set_sensitive: unsafe extern "C" fn(w: *mut GtkWidget, s: c_int) -> (),
    gtk_widget_set_size_request: unsafe extern "C" fn(w: *mut GtkWidget, x: c_int, y: c_int) -> (),
    gtk_widget_set_vexpand: unsafe extern "C" fn(w: *mut GtkWidget, e: c_int) -> (),
    gtk_widget_set_visible: unsafe extern "C" fn(w: *mut GtkWidget, v: c_int) -> (),
    gtk_widget_show: unsafe extern "C" fn(w: *mut GtkWidget) -> (),
    gtk_widget_show_all: unsafe extern "C" fn(w: *mut GtkWidget) -> (),
    gtk_window_new: unsafe extern "C" fn(kind: c_int) -> *mut GtkWidget,
    gtk_window_set_default_size: unsafe extern "C" fn(w: *mut GtkWidget, x: c_int, y: c_int) -> (),
    gtk_window_maximize: unsafe extern "C" fn(w: *mut GtkWidget) -> (),
    gtk_window_fullscreen: unsafe extern "C" fn(w: *mut GtkWidget) -> (),
    gtk_window_unfullscreen: unsafe extern "C" fn(w: *mut GtkWidget) -> (),
    gtk_window_set_icon_name: unsafe extern "C" fn(w: *mut GtkWidget, name: *const c_char) -> (),
    gtk_window_set_position: unsafe extern "C" fn(w: *mut GtkWidget, pos: c_int) -> (),
    gtk_window_set_title: unsafe extern "C" fn(w: *mut GtkWidget, title: *const c_char) -> (),
}
static API: OnceLock<GtkApi> = OnceLock::new();

unsafe fn sym<T>(h: *mut c_void, name: &str) -> Result<T, String> {
    let p = dlsym(h, cs(name).as_ptr());
    if p.is_null() { return Err(format!("GTK3: символ {} не найден", name)); }
    Ok(std::mem::transmute_copy(&p))
}

fn load_gtk() -> Result<&'static GtkApi, String> {
    if let Some(a) = API.get() { return Ok(a); }
    unsafe {
        let h = dlopen(cs("libgtk-3.so.0").as_ptr(), RTLD_LAZY | RTLD_GLOBAL);
        if h.is_null() { return Err("libgtk-3.so.0 не найдена — установите GTK3".into()); }
        let a = GtkApi {
    g_object_ref: sym(h, "g_object_ref")?,
    g_object_unref: sym(h, "g_object_unref")?,
    g_signal_connect_data: sym(h, "g_signal_connect_data")?,
    g_strdup: sym(h, "g_strdup")?,
    gdk_pixbuf_loader_close: sym(h, "gdk_pixbuf_loader_close")?,
    gdk_pixbuf_loader_get_pixbuf: sym(h, "gdk_pixbuf_loader_get_pixbuf")?,
    gdk_pixbuf_loader_new_with_type: sym(h, "gdk_pixbuf_loader_new_with_type")?,
    gdk_pixbuf_loader_write: sym(h, "gdk_pixbuf_loader_write")?,
    gdk_pixbuf_new_from_file: sym(h, "gdk_pixbuf_new_from_file")?,
    gdk_screen_get_default: sym(h, "gdk_screen_get_default")?,
    gtk_box_new: sym(h, "gtk_box_new")?,
    gtk_box_pack_start: sym(h, "gtk_box_pack_start")?,
    gtk_button_new: sym(h, "gtk_button_new")?,
    gtk_button_new_with_label: sym(h, "gtk_button_new_with_label")?,
    gtk_button_set_label: sym(h, "gtk_button_set_label")?,
    gtk_button_set_always_show_image: sym(h, "gtk_button_set_always_show_image")?,
    gtk_button_set_image: sym(h, "gtk_button_set_image")?,
    gtk_check_button_new: sym(h, "gtk_check_button_new")?,
    gtk_container_add: sym(h, "gtk_container_add")?,
    gtk_container_get_children: sym(h, "gtk_container_get_children")?,
    gtk_css_provider_load_from_data: sym(h, "gtk_css_provider_load_from_data")?,
    gtk_css_provider_new: sym(h, "gtk_css_provider_new")?,
    gtk_dialog_run: sym(h, "gtk_dialog_run")?,
    gtk_entry_get_text: sym(h, "gtk_entry_get_text")?,
    gtk_entry_new: sym(h, "gtk_entry_new")?,
    gtk_entry_set_placeholder_text: sym(h, "gtk_entry_set_placeholder_text")?,
    gtk_entry_set_text: sym(h, "gtk_entry_set_text")?,
    gtk_grid_attach: sym(h, "gtk_grid_attach")?,
    gtk_grid_new: sym(h, "gtk_grid_new")?,
    gtk_grid_set_column_spacing: sym(h, "gtk_grid_set_column_spacing")?,
    gtk_grid_set_row_spacing: sym(h, "gtk_grid_set_row_spacing")?,
    gtk_icon_theme_get_default: sym(h, "gtk_icon_theme_get_default")?,
    gtk_icon_theme_has_icon: sym(h, "gtk_icon_theme_has_icon")?,
    gtk_image_new_from_icon_name: sym(h, "gtk_image_new_from_icon_name")?,
    gtk_image_new_from_pixbuf: sym(h, "gtk_image_new_from_pixbuf")?,
    gtk_init_check: sym(h, "gtk_init_check")?,
    gtk_label_new: sym(h, "gtk_label_new")?,
    gtk_label_set_line_wrap: sym(h, "gtk_label_set_line_wrap")?,
    gtk_label_set_selectable: sym(h, "gtk_label_set_selectable")?,
    gtk_label_set_text: sym(h, "gtk_label_set_text")?,
    gtk_label_set_xalign: sym(h, "gtk_label_set_xalign")?,
    gtk_main: sym(h, "gtk_main")?,
    gtk_main_iteration: sym(h, "gtk_main_iteration")?,
    gtk_main_quit: sym(h, "gtk_main_quit")?,
    gtk_message_dialog_new: sym(h, "gtk_message_dialog_new")?,
    gtk_notebook_append_page: sym(h, "gtk_notebook_append_page")?,
    gtk_notebook_new: sym(h, "gtk_notebook_new")?,
    gtk_notebook_set_current_page: sym(h, "gtk_notebook_set_current_page")?,
    gtk_notebook_set_show_tabs: sym(h, "gtk_notebook_set_show_tabs")?,
    gtk_paned_new: sym(h, "gtk_paned_new")?,
    gtk_paned_pack1: sym(h, "gtk_paned_pack1")?,
    gtk_paned_pack2: sym(h, "gtk_paned_pack2")?,
    gtk_progress_bar_new: sym(h, "gtk_progress_bar_new")?,
    gtk_progress_bar_set_fraction: sym(h, "gtk_progress_bar_set_fraction")?,
    gtk_progress_bar_set_text: sym(h, "gtk_progress_bar_set_text")?,
    gtk_scrolled_window_new: sym(h, "gtk_scrolled_window_new")?,
    gtk_scrolled_window_set_policy: sym(h, "gtk_scrolled_window_set_policy")?,
    gtk_style_context_add_class: sym(h, "gtk_style_context_add_class")?,
    gtk_style_context_add_provider_for_screen: sym(h, "gtk_style_context_add_provider_for_screen")?,
    gtk_switch_get_active: sym(h, "gtk_switch_get_active")?,
    gtk_switch_new: sym(h, "gtk_switch_new")?,
    gtk_switch_set_active: sym(h, "gtk_switch_set_active")?,
    gtk_toggle_button_get_active: sym(h, "gtk_toggle_button_get_active")?,
    gtk_toggle_button_new: sym(h, "gtk_toggle_button_new")?,
    gtk_toggle_button_set_active: sym(h, "gtk_toggle_button_set_active")?,
    gtk_widget_destroy: sym(h, "gtk_widget_destroy")?,
    gtk_widget_get_name: sym(h, "gtk_widget_get_name")?,
    gtk_widget_get_style_context: sym(h, "gtk_widget_get_style_context")?,
    gtk_widget_set_hexpand: sym(h, "gtk_widget_set_hexpand")?,
    gtk_widget_set_margin_bottom: sym(h, "gtk_widget_set_margin_bottom")?,
    gtk_widget_set_margin_end: sym(h, "gtk_widget_set_margin_end")?,
    gtk_widget_set_margin_start: sym(h, "gtk_widget_set_margin_start")?,
    gtk_widget_set_margin_top: sym(h, "gtk_widget_set_margin_top")?,
    gtk_widget_set_name: sym(h, "gtk_widget_set_name")?,
    gtk_widget_set_no_show_all: sym(h, "gtk_widget_set_no_show_all")?,
    gtk_widget_set_sensitive: sym(h, "gtk_widget_set_sensitive")?,
    gtk_widget_set_size_request: sym(h, "gtk_widget_set_size_request")?,
    gtk_widget_set_vexpand: sym(h, "gtk_widget_set_vexpand")?,
    gtk_widget_set_visible: sym(h, "gtk_widget_set_visible")?,
    gtk_widget_show: sym(h, "gtk_widget_show")?,
    gtk_widget_show_all: sym(h, "gtk_widget_show_all")?,
    gtk_window_new: sym(h, "gtk_window_new")?,
    gtk_window_set_default_size: sym(h, "gtk_window_set_default_size")?,
    gtk_window_maximize: sym(h, "gtk_window_maximize")?,
    gtk_window_fullscreen: sym(h, "gtk_window_fullscreen")?,
    gtk_window_unfullscreen: sym(h, "gtk_window_unfullscreen")?,
    gtk_window_set_icon_name: sym(h, "gtk_window_set_icon_name")?,
    gtk_window_set_position: sym(h, "gtk_window_set_position")?,
    gtk_window_set_title: sym(h, "gtk_window_set_title")?,
        };
        let _ = API.set(a);
        Ok(API.get().unwrap())
    }
}
fn api() -> &'static GtkApi { load_gtk().expect("GTK3 не загружен") }


fn cs(s: &str) -> CString { CString::new(s).unwrap_or_else(|_| CString::new("").unwrap()) }
fn add_class(w: *mut GtkWidget, cls: &str) { unsafe { (api().gtk_style_context_add_class)((api().gtk_widget_get_style_context)(w), cs(cls).as_ptr()); } }
fn label(text: &str, cls: &str) -> *mut GtkWidget {
    unsafe { let l = (api().gtk_label_new)(cs(text).as_ptr()); (api().gtk_label_set_xalign)(l, 0.0); add_class(l, cls); l }
}
fn btn(label_text: &str, cls: &str) -> *mut GtkWidget {
    unsafe { let b = (api().gtk_button_new_with_label)(cs(label_text).as_ptr()); add_class(b, cls); b }
}
fn connect(instance: gpointer, signal: &str, handler: *const c_void, data: gpointer) {
    unsafe { (api().g_signal_connect_data)(instance, cs(signal).as_ptr(), handler, data, ptr::null(), 0); }
}

const CSS: &str = r#"
window { background: #1a202b; color: #e8edf7; font-family: 'Ubuntu','Cantarell',sans-serif; font-size: 13px; }
.sidebar { background: #131924; border-right: 1px solid #283245; }
.logo { font-size: 19px; font-weight: bold; color: #f2f6ff; }
.sub { font-size: 11px; color: #8c9ab5; }
.navbtn { border: none; border-radius: 8px; padding: 10px 12px; color: #c3cde2; background: transparent; }
.navbtn:hover { background: #24304a; color: #fff; }
.navbtn:checked { background: #2c4a86; color: #fff; font-weight: bold; }
.headtitle { font-size: 20px; font-weight: bold; color: #f2f6ff; }
.headsub { font-size: 12px; color: #8c9ab5; }
.card { background: #222b3b; border: 1px solid #303c52; border-radius: 10px; padding: 12px; }
.stat { font-size: 20px; font-weight: bold; color: #fff; }
.muted { color: #93a2be; font-size: 11px; }
.desc { color: #b7c4dc; font-size: 12px; }
.row { background: #222b3b; border: 1px solid #2d384c; border-radius: 8px; padding: 8px 10px; }
.rowtitle { font-weight: bold; color: #eef3ff; font-size: 13px; }
.badge { color: #7fb0ff; font-size: 11px; font-weight: bold; }
.hint { background: #1f2938; border: 1px solid #2c3a52; border-radius: 8px; padding: 10px; color: #9fb0cf; font-size: 12px; }
.status { color: #8c9ab5; font-size: 11px; }
entry, .btn { background: #2a3548; color: #e8edf7; border: 1px solid #3a4863; border-radius: 7px; padding: 6px 10px; }
.btn:hover { background: #36466a; }
.btn.primary { background: #3267d6; border-color: #4f8cff; color: #fff; }
.btn.danger { background: #8f2d3a; border-color: #c74152; color: #fff; }
"#;

struct Action {
    ctx: *mut Ctx,
    action: String,
    id: String,
    arg: String,
    widget: *mut GtkWidget,
}

struct Ctx {
    win: *mut GtkWidget,
    notebook: *mut GtkWidget,
    nav: [*mut GtkWidget; 11],
    pages: [*mut GtkWidget; 11],
    list_box: [*mut GtkWidget; 11],
    children: [Vec<*mut GtkWidget>; 11],
    search: [*mut GtkWidget; 4], // autostart, packages, services
    status: *mut GtkWidget,
    title: *mut GtkWidget,
    subtitle: *mut GtkWidget,
    junk_total: *mut GtkWidget,
    junk_scan_btn: *mut GtkWidget,
    junk_clean_btn: *mut GtkWidget,
    av_quick_btn: *mut GtkWidget,
    av_full_btn: *mut GtkWidget,
    av_update_btn: *mut GtkWidget,
    current: usize,
    confirm_destroy: bool,
    nav_updating: bool,
    fullscreen: bool,
    fs_btn: *mut GtkWidget,
    path_entry: *mut GtkWidget,
    reg_export: *mut GtkWidget,
    reg_import: *mut GtkWidget,
    reg_check: *mut GtkWidget,
    file_scan_btn: *mut GtkWidget,
    file_del_btn: *mut GtkWidget,
}

impl Ctx {
    fn clear(&mut self, page: usize) {
        for c in self.children[page].drain(..) { unsafe { (api().gtk_widget_destroy)(c); } }
    }
    fn add(&mut self, page: usize, w: *mut GtkWidget) {
        unsafe { (api().gtk_box_pack_start)(self.list_box[page], w, 0, 0, 0); (api().gtk_widget_show_all)(w); }
        self.children[page].push(w);
    }
    fn message(&self, s: &str) {
        unsafe { (api().gtk_label_set_text)(self.status, cs(s).as_ptr()); }
    }
    fn confirm(&self, text: &str) -> bool {
        if !self.confirm_destroy { return true; }
        unsafe {
            let d = (api().gtk_message_dialog_new)(self.win, 0, GTK_MESSAGE_QUESTION, GTK_BUTTONS_YES_NO, cs(text).as_ptr());
            let r = (api().gtk_dialog_run)(d);
            (api().gtk_widget_destroy)(d);
            r == GTK_RESPONSE_YES
        }
    }
}

fn pixbuf_from_bytes(data: &[u8], mime: &str) -> Option<*mut GdkPixbuf> {
    unsafe {
        let mut err: *mut GError = ptr::null_mut();
        let l = (api().gdk_pixbuf_loader_new_with_type)(cs(mime).as_ptr(), &mut err);
        if l.is_null() { return None; }
        let ok = (api().gdk_pixbuf_loader_write)(l, data.as_ptr(), data.len(), &mut err);
        let p = (api().gdk_pixbuf_loader_get_pixbuf)(l);
        if ok != 0 && !p.is_null() { (api().g_object_ref)(p as *mut c_void); }
        (api().gdk_pixbuf_loader_close)(l, &mut err);
        if p.is_null() { None } else { Some(p) }
    }
}

fn icon_image(name: &str, label: &str) -> *mut GtkWidget {
    unsafe {
        if !name.is_empty() {
            let p = if name.starts_with('/') {
                (api().gdk_pixbuf_new_from_file)(cs(name).as_ptr(), ptr::null_mut())
            } else {
                match crate::catalog::local_icon(name) {
                    Some((path, _)) => (api().gdk_pixbuf_new_from_file)(cs(&path.to_string_lossy()).as_ptr(), ptr::null_mut()),
                    None => ptr::null_mut(),
                }
            };
            if !p.is_null() {
                let img = (api().gtk_image_new_from_pixbuf)(p);
                (api().g_object_unref)(p as *mut c_void);
                return img;
            }
            let themed = (api().gtk_icon_theme_has_icon)((api().gtk_icon_theme_get_default)(), cs(name).as_ptr());
            if themed != 0 { return (api().gtk_image_new_from_icon_name)(cs(name).as_ptr(), GTK_ICON_SIZE_DND); }
        }
        let (svg, mime) = crate::catalog::fallback_icon(label);
        if let Some(p) = pixbuf_from_bytes(&svg, &mime) {
            let img = (api().gtk_image_new_from_pixbuf)(p);
            (api().g_object_unref)(p as *mut c_void);
            img
        } else {
            (api().gtk_image_new_from_icon_name)(cs("application-x-executable").as_ptr(), GTK_ICON_SIZE_DND)
        }
    }
}

fn nav_button(icon: &str, text: &str) -> *mut GtkWidget {
    unsafe {
        let b = (api().gtk_toggle_button_new)();
        add_class(b, "navbtn");
        let h = (api().gtk_box_new)(GTK_ORIENTATION_HORIZONTAL, 10);
        let img = (api().gtk_image_new_from_icon_name)(cs(icon).as_ptr(), GTK_ICON_SIZE_MENU);
        (api().gtk_box_pack_start)(h, img, 0, 0, 0);
        (api().gtk_box_pack_start)(h, label(text, "navlabel"), 0, 0, 0);
        (api().gtk_container_add)(b, h);
        b
    }
}

fn row_box(icon: &str, title: &str, desc: &str, meta: &str, badge: &str, control: Option<*mut GtkWidget>) -> *mut GtkWidget {
    unsafe {
        let outer = (api().gtk_box_new)(GTK_ORIENTATION_HORIZONTAL, 12);
        add_class(outer, "row");
        let img = icon_image(icon, title);
        (api().gtk_widget_set_size_request)(img, 34, 34);
        (api().gtk_box_pack_start)(outer, img, 0, 0, 0);
        let info = (api().gtk_box_new)(GTK_ORIENTATION_VERTICAL, 2);
        (api().gtk_box_pack_start)(info, label(title, "rowtitle"), 0, 0, 0);
        if !desc.is_empty() {
            let d = label(desc, "desc");
            (api().gtk_label_set_line_wrap)(d, 1);
            (api().gtk_box_pack_start)(info, d, 0, 0, 0);
        }
        if !meta.is_empty() { (api().gtk_box_pack_start)(info, label(meta, "muted"), 0, 0, 0); }
        (api().gtk_box_pack_start)(outer, info, 1, 1, 0);
        if !badge.is_empty() {
            let b = label(badge, "badge");
            (api().gtk_box_pack_start)(outer, b, 0, 0, 0);
        }
        if let Some(c) = control { (api().gtk_box_pack_start)(outer, c, 0, 0, 0); }
        outer
    }
}

fn action_data(ctx: *mut Ctx, action: &str, id: &str, arg: &str) -> gpointer {
    Box::into_raw(Box::new(Action { ctx, action: action.into(), id: id.into(), arg: arg.into(), widget: ptr::null_mut() })) as gpointer
}

extern "C" fn on_destroy(_w: *mut GtkWidget, _d: gpointer) { unsafe { (api().gtk_main_quit)(); } }

extern "C" fn on_nav(b: *mut GtkWidget, data: gpointer) {
    let ctx = unsafe { &mut *(data as *mut Ctx) };
    if ctx.nav_updating { return; }
    for i in 0..11 {
        if ctx.nav[i] == b {
            ctx.nav_updating = true;
            for j in 0..11 {
                if j != i { unsafe { (api().gtk_toggle_button_set_active)(ctx.nav[j], 0); } }
            }
            unsafe { (api().gtk_toggle_button_set_active)(ctx.nav[i], 1); }
            ctx.nav_updating = false;
            ctx.current = i;
            unsafe { (api().gtk_notebook_set_current_page)(ctx.notebook, i as c_int); }
            ctx.message("");
            render(ctx, i);
            return;
        }
    }
}

extern "C" fn on_refresh(_b: *mut GtkWidget, data: gpointer) {
    let ctx = unsafe { &mut *(data as *mut Ctx) };
    render(ctx, ctx.current);
    ctx.message("Данные обновлены (изменения системы не выполнялись)");
}

extern "C" fn on_search(_e: *mut GtkWidget, data: gpointer) {
    let ctx = unsafe { &mut *(data as *mut Ctx) };
    let page = ctx.current;
    if page == 1 || page == 3 || page == 4 || page == 8 { render(ctx, page); }
}

fn handle_action(a: &Action, b: *mut GtkWidget) {
    let ctx = unsafe { &mut *a.ctx };
    let mut id = a.id.clone();
    let mut arg = a.arg.clone();

    match a.action.as_str() {
        "junk_clean" => {
            let mut keys: Vec<String> = Vec::new();
            // надёжнее: хранить ключи в user-data чекбоксов
            for &w in &ctx.children[2] {
                if let Some(k) = check_key(w) {
                    if check_active(w) { keys.push(k); }
                }
            }
            if keys.is_empty() { ctx.message("Выберите категории для очистки"); return; }
            if !ctx.confirm(&format!("Очистить выбранные категории ({})? Это удалит файлы без восстановления.", keys.len())) { return; }
            let (ok, msg) = crate::model::act("junk_clean", &keys.join(","), "");
            ctx.message(&format!("{}: {}", if ok { "Готово" } else { "Ошибка" }, msg));
            render(ctx, 2);
        }
        "autostart_toggle" => {
            let enabled = unsafe { (api().gtk_switch_get_active)(b) != 0 };
            arg = format!("{}|{}", if enabled { "1" } else { "0" }, a.arg);
            let (ok, msg) = crate::model::act("autostart_toggle", &id, &arg);
            ctx.message(&format!("{}: {}", if ok { "Автозагрузка обновлена" } else { "Ошибка" }, msg));
            render(ctx, 1);
        }
        "package_remove" => {
            if !ctx.confirm(&format!("Полностью удалить «{}» вместе с конфигурацией и неиспользуемыми зависимостями? Потребуется пароль администратора.", a.id)) { return; }
            ctx.message(&format!("Удаление «{}»… подтвердите запрос administrators' прав", a.id));
            let (ok, msg) = crate::model::act("package_remove", &id, "");
            ctx.message(&format!("{}: {}", if ok { "Удалено" } else { "Ошибка" }, msg));
            render(ctx, 3);
        }
        "service_action" => {
            let act = if a.arg == "toggle" { if unsafe { (api().gtk_toggle_button_get_active)(b) != 0 } { "start" } else { "stop" } } else { &a.arg };
            if !ctx.confirm(&format!("{} службу «{}»? Потребуется пароль администратора.", act, id)) { return; }
            let (ok, msg) = crate::model::act("service_action", &id, act);
            ctx.message(&format!("{}: {}", if ok { "Готово" } else { "Ошибка" }, msg));
            render(ctx, 4);
        }
        "tweak_bool" => {
            let enabled = unsafe { (api().gtk_switch_get_active)(b) != 0 };
            let (ok, msg) = crate::model::act("tweak_set", &id, if enabled { "true" } else { "false" });
            ctx.message(&format!("{}: {}", if ok { "Настройка применена" } else { "Ошибка" }, msg));
        }
        "tweak_str" => {
            let val = format!("'{}'", a.arg.replace('\'', ""));
            let (ok, msg) = crate::model::act("tweak_set", &id, &val);
            ctx.message(&format!("{}: {}", if ok { "Настройка применена" } else { "Ошибка" }, msg));
        }
        "catalog_refresh" => {
            ctx.message("Загрузка описаний из Wikipedia и иконок из Iconify…");
            unsafe { (api().gtk_widget_show_all)(ctx.win); while (api().gtk_main_iteration)() != 0 {} }
            let (ok, msg) = crate::model::act("catalog_refresh", "", "");
            ctx.message(&format!("{}: {}", if ok { "Каталог обновлён" } else { "Ошибка" }, msg));
            render(ctx, ctx.current);
        }
        "reg_set" => {
            let val = if !a.widget.is_null() {
                unsafe { std::ffi::CStr::from_ptr((api().gtk_entry_get_text)(a.widget)).to_string_lossy().to_string() }
            } else { a.arg.clone() };
            let (ok, msg) = crate::extra::registry_set(&a.id, &val);
            ctx.message(&format!("{}: {}", if ok { "Готово" } else { "Ошибка" }, msg));
            render(ctx, 8);
        }
        "reg_export" => {
            let path = unsafe { std::ffi::CStr::from_ptr((api().gtk_entry_get_text)(ctx.path_entry)).to_string_lossy().to_string() };
            let (ok, msg) = crate::extra::registry_export(&path);
            ctx.message(&format!("{}: {}", if ok { "Сохранено" } else { "Ошибка" }, msg));
        }
        "reg_import" => {
            if !ctx.confirm("Восстановить настройки/реестр из файла? Текущие значения будут перезаписаны.") { return; }
            let path = unsafe { std::ffi::CStr::from_ptr((api().gtk_entry_get_text)(ctx.path_entry)).to_string_lossy().to_string() };
            let (ok, msg) = crate::extra::registry_import(&path);
            ctx.message(&format!("{}: {}", if ok { "Восстановлено" } else { "Ошибка" }, msg));
            render(ctx, 8);
        }
        "reg_check" => {
            let rows = crate::model::broken_links();
            ctx.message(if rows.is_empty() { "Битых ссылок не найдено" } else { "Найдены битые ссылки — см. список" });
            render(ctx, 8);
        }
        "file_scan" => { render(ctx, 9); ctx.message("Поиск дубликатов и крупных файлов завершён"); }
        "files_delete" => {
            let mut keys: Vec<String> = Vec::new();
            for &w in &ctx.children[9] { if let Some(k) = check_key(w) { if check_active(w) { keys.push(k); } } }
            if keys.is_empty() { ctx.message("Выберите лишние копии"); return; }
            if !ctx.confirm(&format!("Удалить {} выбранных копий? Оригиналы останутся.", keys.len())) { return; }
            let (ok, msg) = crate::extra::delete_files(&keys.join(","));
            ctx.message(&format!("{}: {}", if ok { "Готово" } else { "Ошибка" }, msg));
            render(ctx, 9);
        }
        "process_kill" => {
            if !ctx.confirm(&format!("Завершить процесс PID {}?", a.id)) { return; }
            let (ok, msg) = crate::extra::process_kill(&a.id);
            ctx.message(&format!("{}: {}", if ok { "Готово" } else { "Ошибка" }, msg));
            render(ctx, 10);
        }
        "fullscreen" => {
            ctx.fullscreen = !ctx.fullscreen;
            unsafe {
                if ctx.fullscreen { (api().gtk_window_fullscreen)(ctx.win); (api().gtk_button_set_label)(ctx.fs_btn, cs("Оконный режим").as_ptr()); }
                else { (api().gtk_window_unfullscreen)(ctx.win); (api().gtk_button_set_label)(ctx.fs_btn, cs("Полный экран").as_ptr()); }
            }
        }
        "junk_scan" => { render(ctx, 2); ctx.message("Сканирование завершено"); }
        "antivirus_scan" | "antivirus_update" => {
            ctx.message(if a.action == "antivirus_update" { "Обновление антивирусных баз…" } else { "Антивирусная проверка… (может занять несколько минут)" });
            unsafe { (api().gtk_widget_show_all)(ctx.win); while (api().gtk_main_iteration)() != 0 {} }
            let (ok, msg) = crate::model::act(&a.action, "", &a.arg);
            ctx.message(&format!("{}: {}", if ok { "Готово" } else { "Ошибка" }, msg));
            render(ctx, ctx.current);
        }
        _ => {}
    }
    let _ = &mut id;
}

extern "C" fn on_action(b: *mut GtkWidget, data: gpointer) {
    handle_action(unsafe { &*(data as *mut Action) }, b);
}
extern "C" fn on_notify(b: *mut GtkWidget, _pspec: *mut c_void, data: gpointer) {
    handle_action(unsafe { &*(data as *mut Action) }, b);
}


fn set_check_key(w: *mut GtkWidget, key: &str) {
    unsafe { (api().gtk_widget_set_name)(w, cs(key).as_ptr()); }
}
fn check_key(row: *mut GtkWidget) -> Option<String> {
    unsafe {
        let list = (api().gtk_container_get_children)(row);
        if list.is_null() { return None; }
        let first = (*list).data as *mut GtkWidget;
        let cl = (api().gtk_container_get_children)(first);
        if cl.is_null() { return None; }
        let chk = (*cl).data as *mut GtkWidget;
        if chk.is_null() { return None; }
        let name = (api().gtk_widget_get_name)(chk);
        if name.is_null() { None } else { Some(std::ffi::CStr::from_ptr(name).to_string_lossy().to_string()) }
    }
}
fn check_active(row: *mut GtkWidget) -> bool {
    unsafe {
        let list = (api().gtk_container_get_children)(row);
        if list.is_null() { return false; }
        let first = (*list).data as *mut GtkWidget;
        let cl = (api().gtk_container_get_children)(first);
        if cl.is_null() { return false; }
        (api().gtk_toggle_button_get_active)((*cl).data as *mut GtkWidget) != 0
    }
}

fn attach_action(w: *mut GtkWidget, ctx: *mut Ctx, action: &str, id: &str, arg: &str) {
    connect(w as gpointer, "clicked", on_action as *const c_void, action_data(ctx, action, id, arg));
}
fn attach_toggle(w: *mut GtkWidget, ctx: *mut Ctx, action: &str, id: &str, arg: &str) {
    connect(w as gpointer, "notify::active", on_notify as *const c_void, action_data(ctx, action, id, arg));
}

fn card(title: &str, value: &str, sub: &str) -> *mut GtkWidget {
    unsafe {
        let c = (api().gtk_box_new)(GTK_ORIENTATION_VERTICAL, 4);
        add_class(c, "card");
        (api().gtk_box_pack_start)(c, label(title, "muted"), 0, 0, 0);
        let v = label(value, "stat");
        (api().gtk_label_set_line_wrap)(v, 1);
        (api().gtk_box_pack_start)(c, v, 0, 0, 0);
        (api().gtk_box_pack_start)(c, label(sub, "muted"), 0, 0, 0);
        c
    }
}

fn render_dashboard(ctx: &mut Ctx) {
    ctx.clear(0);
    let s = crate::model::system();
    unsafe {
        let grid = (api().gtk_grid_new)();
        (api().gtk_grid_set_column_spacing)(grid, 12);
        (api().gtk_grid_set_row_spacing)(grid, 12);
        let os_sub = format!("{} • {}", s.host, s.arch);
        let kern_title = if s.is_win { "Версия Windows" } else { "Ядро Linux" };
        let pkg_title = if s.is_win { "Установлено программ" } else { "Установлено пакетов" };
        let pkg_sub = if s.is_win { "реестр / winget / Store" } else { "dpkg + snap + flatpak" };
        let up_sub = if s.is_win { "Сведения о сеансе" } else { "С текущей загрузки" };
        (api().gtk_grid_attach)(grid, card("Операционная система", &s.os, &os_sub), 0, 0, 1, 1);
        (api().gtk_grid_attach)(grid, card(kern_title, &s.kernel, &s.arch), 1, 0, 1, 1);
        (api().gtk_grid_attach)(grid, card(pkg_title, &s.packages.to_string(), pkg_sub), 0, 1, 1, 1);
        (api().gtk_grid_attach)(grid, card(if s.is_win { "Последняя загрузка" } else { "Время работы" }, &s.uptime, up_sub), 1, 1, 1, 1);
        ctx.add(0, grid);

        let used = s.mem_total_mb.saturating_sub(s.mem_avail_mb);
        let mem_pct = if s.mem_total_mb > 0 { used as f64 / s.mem_total_mb as f64 } else { 0.0 };
        let mem = (api().gtk_box_new)(GTK_ORIENTATION_VERTICAL, 8);
        add_class(mem, "card");
        (api().gtk_box_pack_start)(mem, label("Память и диск", "rowtitle"), 0, 0, 0);
        (api().gtk_box_pack_start)(mem, label(&format!("Оперативная память: {} / {} ({}%)", crate::fmt_size(used * 1048576), crate::fmt_size(s.mem_total_mb * 1048576), (mem_pct * 100.0) as u32), "desc"), 0, 0, 0);
        let bar = (api().gtk_progress_bar_new)();
        (api().gtk_progress_bar_set_fraction)(bar, mem_pct);
        (api().gtk_box_pack_start)(mem, bar, 0, 0, 0);
        (api().gtk_box_pack_start)(mem, label(&format!("Диск: {}", s.disk), "desc"), 0, 0, 0);
        let dbar = (api().gtk_progress_bar_new)();
        (api().gtk_progress_bar_set_fraction)(dbar, s.disk_pct as f64 / 100.0);
        (api().gtk_box_pack_start)(mem, dbar, 0, 0, 0);
        ctx.add(0, mem);

        let sys = (api().gtk_box_new)(GTK_ORIENTATION_VERTICAL, 6);
        add_class(sys, "card");
        (api().gtk_box_pack_start)(sys, label("Сведения о системе", "rowtitle"), 0, 0, 0);
        for (k, v) in [
            ("Имя хоста", s.host.clone()), ("Пользователь", s.user.clone()),
            ("Рабочая среда", s.desktop.clone()), ("Доступно ОЗУ", crate::fmt_size(s.mem_avail_mb * 1048576)),
            ("Диск", s.disk.clone()),
        ] { (api().gtk_box_pack_start)(sys, label(&format!("{}: {}", k, v), "desc"), 0, 0, 0); }
        ctx.add(0, sys);

        let hint = label("Бесплатный аналог Reg Organizer: автозагрузка, полное удаление программ, очистка, службы и настройки. Операции,
 требующие прав администратора, выполняются через pkexec / UAC.", "hint");
        (api().gtk_label_set_line_wrap)(hint, 1);
        ctx.add(0, hint);
    }
}

fn render_list(ctx: &mut Ctx, page: usize, rows: Vec<crate::model::Row>, filter: &str) {
    ctx.clear(page);
    let q = filter.trim().to_lowercase();
    let mut count = 0usize;
    let mut shown = 0usize;
    for r in rows {
        if !q.is_empty() && !format!("{} {} {} {}", r.title, r.desc, r.meta, r.badge).to_lowercase().contains(&q) { continue; }
        count += 1;
        if shown >= 300 { continue; }
        shown += 1;
        let ctrl: Option<*mut GtkWidget> = match r.kind.as_str() {
            "toggle" => {
                unsafe {
                    let sw = (api().gtk_switch_new)();
                    (api().gtk_switch_set_active)(sw, if r.enabled { 1 } else { 0 });
                    attach_toggle(sw, ctx, "autostart_toggle", &r.id, &r.kind);
                    Some(sw)
                }
            }
            "check" => {
                unsafe {
                    let c = (api().gtk_check_button_new)();
                    (api().gtk_toggle_button_set_active)(c, if r.enabled { 1 } else { 0 });
                    set_check_key(c, &r.id);
                    Some(c)
                }
            }
            "remove" => {
                let b = btn("Удалить", "btn danger");
                attach_action(b, ctx, "package_remove", &r.id, "");
                Some(b)
            }
            "service" => {
                let h = unsafe { (api().gtk_box_new)(GTK_ORIENTATION_HORIZONTAL, 6) };
                let b = btn(if r.enabled { "Остановить" } else { "Запустить" }, "btn");
                attach_action(b, ctx, "service_action", &r.id, "toggle");
                let b2 = btn("↻", "btn");
                attach_action(b2, ctx, "service_action", &r.id, "restart");
                unsafe { (api().gtk_box_pack_start)(h, b, 0, 0, 0); (api().gtk_box_pack_start)(h, b2, 0, 0, 0); }
                Some(h)
            }
            "tweak_bool" => {
                unsafe {
                    let sw = (api().gtk_switch_new)();
                    (api().gtk_switch_set_active)(sw, if r.enabled { 1 } else { 0 });
                    // id содержит schema|key|kind; arg не нужен
                    attach_toggle(sw, ctx, "tweak_bool", &r.id, "");
                    Some(sw)
                }
            }
            "registry_set" => {
                let h = unsafe { (api().gtk_box_new)(GTK_ORIENTATION_HORIZONTAL, 6) };
                let e = unsafe { (api().gtk_entry_new)() };
                unsafe { (api().gtk_entry_set_text)(e, cs(&r.desc).as_ptr()); (api().gtk_box_pack_start)(h, e, 0, 0, 0); }
                let val = unsafe { std::ffi::CStr::from_ptr((api().gtk_entry_get_text)(e)).to_string_lossy().to_string() };
                let a = Box::into_raw(Box::new(Action { ctx: ctx as *mut Ctx, action: "reg_set".into(), id: r.id.clone(), arg: val, widget: ptr::null_mut() })) as gpointer;
                connect(e as gpointer, "activate", on_action as *const c_void, a);
                let b = btn("Применить", "btn");
                let a2 = Box::into_raw(Box::new(Action { ctx: ctx as *mut Ctx, action: "reg_set".into(), id: r.id.clone(), arg: String::new(), widget: e })) as gpointer;
                connect(b as gpointer, "clicked", on_action as *const c_void, a2);
                unsafe { (api().gtk_box_pack_start)(h, b, 0, 0, 0); }
                Some(h)
            }
            "process" => {
                let b = btn("Завершить", "btn danger");
                attach_action(b, ctx, "process_kill", &r.id, "");
                Some(b)
            }
            "tweak_str" => {
                let h = unsafe { (api().gtk_box_new)(GTK_ORIENTATION_HORIZONTAL, 6) };
                let e = unsafe { (api().gtk_entry_new)() };
                unsafe { (api().gtk_entry_set_text)(e, cs(&r.badge).as_ptr()); (api().gtk_box_pack_start)(h, e, 0, 0, 0); }
                let parts: Vec<&str> = r.id.splitn(3, '|').collect();
                let b = btn("Применить", "btn");
                let arg = unsafe { std::ffi::CStr::from_ptr((api().gtk_entry_get_text)(e)).to_string_lossy().to_string() };
                // значение читается в момент нажатия через charge callback ниже
                let a = Box::into_raw(Box::new(Action { ctx: ctx as *mut Ctx, widget: ptr::null_mut(), action: "tweak_str".into(), id: parts.get(0).copied().unwrap_or("").to_string() + "|" + parts.get(1).copied().unwrap_or("") + "|str", arg })) as gpointer;
                connect(b as gpointer, "clicked", on_action as *const c_void, a);
                unsafe { (api().gtk_box_pack_start)(h, b, 0, 0, 0); }
                Some(h)
            }
            _ => None,
        };
        ctx.add(page, row_box(&r.icon, &r.title, &r.desc, &r.meta, &r.badge, ctrl));
    }
    if count == 0 {
        ctx.add(page, label("Ничего не найдено", "muted"));
    } else if count > shown {
        ctx.add(page, label(&format!("Показано {} из {} — уточните поиск", shown, count), "muted"));
    }
    let _ = (page, ctx);
}


fn update_tools(ctx: &Ctx, page: usize) {
    unsafe {
        (api().gtk_widget_set_visible)(ctx.search[0], if page == 1 { 1 } else { 0 });
        (api().gtk_widget_set_visible)(ctx.search[1], if page == 3 { 1 } else { 0 });
        (api().gtk_widget_set_visible)(ctx.search[2], if page == 4 { 1 } else { 0 });
        (api().gtk_widget_set_visible)(ctx.junk_total, if page == 2 { 1 } else { 0 });
        (api().gtk_widget_set_visible)(ctx.junk_scan_btn, if page == 2 { 1 } else { 0 });
        (api().gtk_widget_set_visible)(ctx.junk_clean_btn, if page == 2 { 1 } else { 0 });
        (api().gtk_widget_set_visible)(ctx.av_quick_btn, if page == 7 { 1 } else { 0 });
        (api().gtk_widget_set_visible)(ctx.av_full_btn, if page == 7 { 1 } else { 0 });
        (api().gtk_widget_set_visible)(ctx.av_update_btn, if page == 7 { 1 } else { 0 });
        (api().gtk_widget_set_visible)(ctx.search[3], if page == 8 { 1 } else { 0 });
        (api().gtk_widget_set_visible)(ctx.path_entry, if page == 8 || page == 9 { 1 } else { 0 });
        (api().gtk_widget_set_visible)(ctx.reg_export, if page == 8 { 1 } else { 0 });
        (api().gtk_widget_set_visible)(ctx.reg_import, if page == 8 { 1 } else { 0 });
        (api().gtk_widget_set_visible)(ctx.reg_check, if page == 8 { 1 } else { 0 });
        (api().gtk_widget_set_visible)(ctx.file_scan_btn, if page == 9 { 1 } else { 0 });
        (api().gtk_widget_set_visible)(ctx.file_del_btn, if page == 9 { 1 } else { 0 });
    }
}

fn render(ctx: &mut Ctx, page: usize) {
    unsafe {
        (api().gtk_notebook_set_current_page)(ctx.notebook, page as c_int);
        // Подставляем разумный путь по умолчанию: файл бэкапа для реестра, папка для поиска файлов
        let cur = std::ffi::CStr::from_ptr((api().gtk_entry_get_text)(ctx.path_entry)).to_string_lossy().to_string();
        if let Ok(home) = std::env::var("HOME") {
            let bk = format!("{}/.local/share/lin-organizer/backup.ini", home);
            if page == 8 && (cur == home || cur.is_empty()) { (api().gtk_entry_set_text)(ctx.path_entry, cs(&bk).as_ptr()); }
            if page == 9 && cur == bk { (api().gtk_entry_set_text)(ctx.path_entry, cs(&home).as_ptr()); }
        }
    }
    update_tools(ctx, page);
    match page {
        0 => {
            render_dashboard(ctx);
            unsafe {
                (api().gtk_label_set_text)(ctx.title, cs("Обзор системы").as_ptr());
                (api().gtk_label_set_text)(ctx.subtitle, cs("Бесплатный аналог Reg Organizer — нативное приложение").as_ptr());
            }
        }
        1 => {
            let q = unsafe { std::ffi::CStr::from_ptr((api().gtk_entry_get_text)(ctx.search[0])).to_string_lossy().to_string() };
            render_list(ctx, 1, crate::model::autostart(), &q);
            unsafe { (api().gtk_label_set_text)(ctx.title, cs("Автозагрузка").as_ptr()); (api().gtk_label_set_text)(ctx.subtitle, cs("Программы, запускающиеся при входе в систему").as_ptr()); }
        }
        2 => {
            let rows = crate::model::junk();
            let total: u64 = rows.iter().filter_map(|r| {
                let parts: Vec<&str> = r.badge.split(' ').collect();
                let n: f64 = parts.first().and_then(|x| x.replace(',', ".").parse().ok())?;
                let mul = match parts.get(1).copied() { Some("КБ") => 1024.0, Some("МБ") => 1048576.0, Some("ГБ") => 1073741824.0, _ => 1.0 };
                Some((n * mul) as u64)
            }).sum();
            unsafe { (api().gtk_label_set_text)(ctx.junk_total, cs(&format!("Найдено: {}", crate::fmt_size(total))).as_ptr()); }
            render_list(ctx, 2, rows, "");
            unsafe { (api().gtk_label_set_text)(ctx.title, cs("Очистка мусора").as_ptr()); (api().gtk_label_set_text)(ctx.subtitle, cs("Кэш, миниатюры, корзина и временные файлы").as_ptr()); }
        }
        3 => {
            let q = unsafe { std::ffi::CStr::from_ptr((api().gtk_entry_get_text)(ctx.search[1])).to_string_lossy().to_string() };
            render_list(ctx, 3, crate::model::packages(&q), "");
            unsafe { (api().gtk_label_set_text)(ctx.title, cs("Программы и пакеты").as_ptr()); (api().gtk_label_set_text)(ctx.subtitle, cs("Полное удаление: dpkg purge + autoremove, snap, flatpak").as_ptr()); }
        }
        4 => {
            let q = unsafe { std::ffi::CStr::from_ptr((api().gtk_entry_get_text)(ctx.search[2])).to_string_lossy().to_string() };
            render_list(ctx, 4, crate::model::services(), &q);
            unsafe { (api().gtk_label_set_text)(ctx.title, cs("Службы").as_ptr()); (api().gtk_label_set_text)(ctx.subtitle, cs("Управление systemd / службами Windows").as_ptr()); }
        }
        5 => {
            render_list(ctx, 5, crate::model::tweaks(), "");
            unsafe { (api().gtk_label_set_text)(ctx.title, cs("Настройки системы").as_ptr()); (api().gtk_label_set_text)(ctx.subtitle, cs("Параметры GNOME / Windows").as_ptr()); }
        }
        6 => {
            render_list(ctx, 6, crate::model::env(), "");
            unsafe { (api().gtk_label_set_text)(ctx.title, cs("Окружение").as_ptr()); (api().gtk_label_set_text)(ctx.subtitle, cs("Переменные текущего сеанса").as_ptr()); }
        }
        7 => {
            render_list(ctx, 7, crate::model::antivirus(), "");
            unsafe { (api().gtk_label_set_text)(ctx.title, cs("Антивирус").as_ptr()); (api().gtk_label_set_text)(ctx.subtitle, cs("Встроенный антивирус без рекламы и внешних программ").as_ptr()); }
        }
        8 => {
            let q = unsafe { std::ffi::CStr::from_ptr((api().gtk_entry_get_text)(ctx.search[3])).to_string_lossy().to_string() };
            render_list(ctx, 8, crate::model::registry(&q), "");
            unsafe { (api().gtk_label_set_text)(ctx.title, cs("Реестр и настройки").as_ptr()); (api().gtk_label_set_text)(ctx.subtitle, cs("Просмотр/правка, экспорт и импорт, проверка битых ссылок").as_ptr()); }
        }
        9 => {
            let dir = unsafe { std::ffi::CStr::from_ptr((api().gtk_entry_get_text)(ctx.path_entry)).to_string_lossy().to_string() };
            render_list(ctx, 9, crate::model::file_scan(if dir.trim().is_empty() { "." } else { &dir }), "");
            unsafe { (api().gtk_label_set_text)(ctx.title, cs("Дубликаты и большие файлы").as_ptr()); (api().gtk_label_set_text)(ctx.subtitle, cs("Поиск копий по размеру и хэшу + крупные файлы").as_ptr()); }
        }
        10 => {
            render_list(ctx, 10, crate::model::processes(), "");
            unsafe { (api().gtk_label_set_text)(ctx.title, cs("Процессы").as_ptr()); (api().gtk_label_set_text)(ctx.subtitle, cs("Диспетчер процессов: завершение по PID").as_ptr()); }
        }
        _ => {}
    }
}

pub fn run() { run_tab(0); }

pub fn run_tab(initial: usize) {
    unsafe {
        if let Err(e) = load_gtk() { eprintln!("{}", e); return; }
        let mut argc: c_int = 0;
        let mut argv: *mut *mut c_char = ptr::null_mut();
        if (api().gtk_init_check)(&mut argc, &mut argv) == 0 {
            eprintln!("Не удалось инициализировать GTK3 — установите libgtk-3-0");
            return;
        }
        let css = (api().gtk_css_provider_new)();
        (api().gtk_css_provider_load_from_data)(css, cs(CSS).as_ptr(), -1, ptr::null_mut());
        (api().gtk_style_context_add_provider_for_screen)((api().gdk_screen_get_default)(), css as *mut GtkStyleProvider, GTK_STYLE_PROVIDER_PRIORITY_USER);

        let win = (api().gtk_window_new)(GTK_WINDOW_TOPLEVEL);
        (api().gtk_window_set_title)(win, cs("Lin Organizer — бесплатный аналог Reg Organizer").as_ptr());
        (api().gtk_window_set_default_size)(win, 1280, 820);
        (api().gtk_window_set_position)(win, GTK_WIN_POS_CENTER);
        (api().gtk_window_set_icon_name)(win, cs("applications-system").as_ptr());
        connect(win as gpointer, "destroy", on_destroy as *const c_void, ptr::null_mut());

        let paned = (api().gtk_paned_new)(GTK_ORIENTATION_HORIZONTAL);
        (api().gtk_container_add)(win, paned);

        let sidebar = (api().gtk_box_new)(GTK_ORIENTATION_VERTICAL, 4);
        add_class(sidebar, "sidebar");
        (api().gtk_widget_set_size_request)(sidebar, 236, -1);
        (api().gtk_widget_set_margin_top)(sidebar, 14);
        (api().gtk_widget_set_margin_bottom)(sidebar, 12);
        (api().gtk_widget_set_margin_start)(sidebar, 10);
        (api().gtk_widget_set_margin_end)(sidebar, 10);
        (api().gtk_paned_pack1)(paned, sidebar, 0, 0);

        let brand = (api().gtk_box_new)(GTK_ORIENTATION_VERTICAL, 2);
        (api().gtk_widget_set_margin_bottom)(brand, 14);
        (api().gtk_box_pack_start)(brand, label("Lin Organizer", "logo"), 0, 0, 0);
        (api().gtk_box_pack_start)(brand, label("бесплатный аналог Reg Organizer", "sub"), 0, 0, 0);
        (api().gtk_box_pack_start)(sidebar, brand, 0, 0, 0);

        let nav_defs = [
            ("computer", "Обзор системы"), ("preferences-desktop", "Автозагрузка"),
            ("user-trash", "Очистка мусора"), ("applications-system", "Программы и пакеты"),
            ("system-run", "Службы"), ("preferences-system", "Настройки системы"),
            ("utilities-terminal", "Окружение"), ("security-high", "Антивирус"),
            ("preferences-system", "Реестр и настройки"), ("edit-copy", "Файлы: дубликаты"),
            ("system-run", "Процессы"),
        ];
        let mut nav = [ptr::null_mut(); 11];
        for (i, (icon, name)) in nav_defs.iter().enumerate() {
            nav[i] = nav_button(icon, name);
            (api().gtk_box_pack_start)(sidebar, nav[i], 0, 0, 0);
        }
        let cat_btn = btn("Обновить каталог", "btn");
        (api().gtk_widget_set_margin_top)(cat_btn, 18);
        (api().gtk_box_pack_start)(sidebar, cat_btn, 0, 0, 0);
        let status = label("Готово", "status");
        (api().gtk_label_set_line_wrap)(status, 1);
        (api().gtk_widget_set_margin_top)(status, 8);
        (api().gtk_box_pack_start)(sidebar, status, 1, 1, 0);

        let right = (api().gtk_box_new)(GTK_ORIENTATION_VERTICAL, 0);
        (api().gtk_paned_pack2)(paned, right, 1, 0);
        let header = (api().gtk_box_new)(GTK_ORIENTATION_VERTICAL, 2);
        add_class(header, "card");
        (api().gtk_widget_set_margin_top)(header, 10);
        (api().gtk_widget_set_margin_start)(header, 10);
        (api().gtk_widget_set_margin_end)(header, 10);
        (api().gtk_widget_set_margin_bottom)(header, 10);
        let title = label("Обзор системы", "headtitle");
        let subtitle = label("Бесплатный аналог Reg Organizer", "headsub");
        let tools = (api().gtk_box_new)(GTK_ORIENTATION_HORIZONTAL, 8);
        (api().gtk_widget_set_margin_top)(tools, 8);
        let search0 = (api().gtk_entry_new)(); (api().gtk_entry_set_placeholder_text)(search0, cs("Поиск в автозагрузке...").as_ptr());
        let search1 = (api().gtk_entry_new)(); (api().gtk_entry_set_placeholder_text)(search1, cs("Поиск программы или пакета...").as_ptr());
        let search2 = (api().gtk_entry_new)(); (api().gtk_entry_set_placeholder_text)(search2, cs("Поиск службы...").as_ptr());
        let search3 = (api().gtk_entry_new)(); (api().gtk_entry_set_placeholder_text)(search3, cs("Поиск по реестру/настройкам...").as_ptr());
        let path_entry = (api().gtk_entry_new)();
        let default_dir = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_else(|_| ".".into());
        (api().gtk_entry_set_text)(path_entry, cs(&default_dir).as_ptr());
        for e in [search0, search1, search2, search3, path_entry] { (api().gtk_box_pack_start)(tools, e, 1, 1, 0); }
        let junk_total = label("", "badge");
        let scan_btn = btn("↻ Сканировать", "btn primary");
        let clean_btn = btn("Очистить выбранное", "btn danger");
        let refresh_btn = btn("↻ Обновить", "btn");
        (api().gtk_box_pack_start)(tools, junk_total, 0, 0, 0);
        (api().gtk_box_pack_start)(tools, scan_btn, 0, 0, 0);
        (api().gtk_box_pack_start)(tools, clean_btn, 0, 0, 0);
        (api().gtk_box_pack_start)(tools, refresh_btn, 0, 0, 0);
        let fs_btn = btn("Полный экран", "btn");
        let reg_export = btn("Экспорт", "btn");
        let reg_import = btn("Импорт", "btn");
        let reg_check = btn("Проверить ссылки", "btn");
        let file_scan_btn = btn("Сканировать", "btn primary");
        let file_del_btn = btn("Удалить копии", "btn danger");
        for b in [reg_export, reg_import, reg_check, file_scan_btn, file_del_btn] {
            (api().gtk_widget_set_no_show_all)(b, 1);
            (api().gtk_box_pack_start)(tools, b, 0, 0, 0);
        }
        let av_quick_btn = btn("Быстрая проверка", "btn primary");
        let av_full_btn = btn("Полная проверка", "btn");
        let av_update_btn = btn("↻ Обновить базы", "btn");
        for b in [av_quick_btn, av_full_btn, av_update_btn] {
            (api().gtk_widget_set_no_show_all)(b, 1);
            (api().gtk_box_pack_start)(tools, b, 0, 0, 0);
        }

        (api().gtk_box_pack_start)(header, title, 0, 0, 0);
        (api().gtk_box_pack_start)(header, subtitle, 0, 0, 0);
        (api().gtk_box_pack_start)(header, tools, 0, 0, 0);
        (api().gtk_box_pack_start)(right, header, 0, 0, 0);

        let notebook = (api().gtk_notebook_new)();
        (api().gtk_notebook_set_show_tabs)(notebook, 0);
        (api().gtk_box_pack_start)(right, notebook, 1, 1, 0);

        let mut pages = [ptr::null_mut(); 11];
        let mut list_box = [ptr::null_mut(); 11];
        for i in 0..11 {
            let sw = (api().gtk_scrolled_window_new)(ptr::null_mut(), ptr::null_mut());
            (api().gtk_scrolled_window_set_policy)(sw, GTK_POLICY_NEVER, GTK_POLICY_AUTOMATIC);
            let vbox = (api().gtk_box_new)(GTK_ORIENTATION_VERTICAL, 8);
            (api().gtk_widget_set_vexpand)(vbox, 0);
            (api().gtk_widget_set_margin_top)(vbox, 10);
            (api().gtk_widget_set_margin_bottom)(vbox, 20);
            (api().gtk_widget_set_margin_start)(vbox, 12);
            (api().gtk_widget_set_margin_end)(vbox, 12);
            (api().gtk_container_add)(sw, vbox);
            (api().gtk_notebook_append_page)(notebook, sw, ptr::null_mut());
            pages[i] = sw;
            list_box[i] = vbox;
        }

        let mut ctx = Box::new(Ctx {
            win, notebook, nav, pages, list_box,
            children: Default::default(),
            search: [search0, search1, search2, search3],
            status, title, subtitle, junk_total, junk_scan_btn: scan_btn, junk_clean_btn: clean_btn,
            av_quick_btn, av_full_btn, av_update_btn,
            path_entry, reg_export, reg_import, reg_check, file_scan_btn, file_del_btn,
            current: 0, confirm_destroy: true, nav_updating: false, fullscreen: false, fs_btn: ptr::null_mut(),
        });
        let ctx_ptr = &mut *ctx as *mut Ctx;

        for i in 0..11 { connect(ctx.nav[i] as gpointer, "toggled", on_nav as *const c_void, ctx_ptr as gpointer); }
        connect(refresh_btn as gpointer, "clicked", on_refresh as *const c_void, ctx_ptr as gpointer);
        for e in [search0, search1, search2, search3, path_entry] {
            (api().gtk_widget_set_no_show_all)(e, 1);
            connect(e as gpointer, "changed", on_search as *const c_void, ctx_ptr as gpointer);
        }
        (api().gtk_widget_set_no_show_all)(junk_total, 1);
        (api().gtk_widget_set_no_show_all)(scan_btn, 1);
        (api().gtk_widget_set_no_show_all)(clean_btn, 1);
        attach_action(av_quick_btn, ctx_ptr, "antivirus_scan", "", "quick");
        attach_action(av_full_btn, ctx_ptr, "antivirus_scan", "", "full");
        attach_action(av_update_btn, ctx_ptr, "antivirus_update", "", "");
        attach_action(scan_btn, ctx_ptr, "junk_scan", "", "");
        attach_action(clean_btn, ctx_ptr, "junk_clean", "", "");
        attach_action(cat_btn, ctx_ptr, "catalog_refresh", "", "");
        attach_action(fs_btn, ctx_ptr, "fullscreen", "", "");
        attach_action(reg_export, ctx_ptr, "reg_export", "", "");
        attach_action(reg_import, ctx_ptr, "reg_import", "", "");
        attach_action(reg_check, ctx_ptr, "reg_check", "", "");
        attach_action(file_scan_btn, ctx_ptr, "file_scan", "", "");
        attach_action(file_del_btn, ctx_ptr, "files_delete", "", "");
        let tab = initial.min(10);
        (api().gtk_toggle_button_set_active)(nav[tab], 1);
        render(&mut *ctx_ptr, tab);

        ctx.fs_btn = fs_btn;
        (api().gtk_widget_show_all)(win);
        (api().gtk_window_maximize)(win);
        render(&mut *ctx_ptr, tab);
        println!("Lin Organizer запущен (нативный интерфейс GTK3)");
        (api().gtk_main)();
    }
}
