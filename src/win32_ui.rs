// Нативный Win32 GUI для Lin Organizer (только std + Win32 FFI, без браузера и HTTP-сервера).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use crate::model::{self, Row, SysInfo};

type HWND = *mut c_void; type HINSTANCE = *mut c_void; type HICON = *mut c_void;
type HCURSOR = *mut c_void; type HBRUSH = *mut c_void; type HDC = *mut c_void;
type HFONT = *mut c_void; type HMENU = *mut c_void;
type WPARAM = usize; type LPARAM = isize; type LRESULT = isize;
type UINT = u32; type BOOL = i32; type COLORREF = u32;
type WNDPROC = unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT;

const WS_CHILD: u32 = 0x4000_0000; const WS_VISIBLE: u32 = 0x1000_0000;
const WS_BORDER: u32 = 0x0080_0000; const WS_TABSTOP: u32 = 0x0001_0000;
const WS_VSCROLL: u32 = 0x0020_0000; const WS_EX_CLIENTEDGE: u32 = 0x0000_0200;
const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000; const BS_OWNERDRAW: u32 = 0x000B;
const ES_AUTOHSCROLL: u32 = 0x0080;
const LVS_REPORT: u32 = 1; const LVS_SINGLESEL: u32 = 4; const LVS_SHOWSELALWAYS: u32 = 8;
const LVS_EX_CHECKBOXES: usize = 0x0004; const LVS_EX_FULLROWSELECT: usize = 0x0020;
const LVS_EX_GRIDLINES: usize = 1; const LVS_EX_DOUBLEBUFFER: usize = 0x0001_0000;
const LVIF_TEXT: u32 = 1; const LVIF_IMAGE: u32 = 2; const LVCFMT_LEFT: i32 = 0;
const LVCF_FMT: u32 = 1; const LVCF_WIDTH: u32 = 2; const LVCF_TEXT: u32 = 4;
const LVCF_SUBITEM: u32 = 8; const LVIS_STATEIMAGEMASK: u32 = 0xF000; const LVNI_SELECTED: u32 = 2;
const LVM_FIRST: UINT = 0x1000;
const LVM_SETIMAGELIST: UINT = LVM_FIRST + 3; const LVM_DELETEALLITEMS: UINT = LVM_FIRST + 9;
const LVM_GETNEXTITEM: UINT = LVM_FIRST + 12; const LVM_SETCOLUMNWIDTH: UINT = LVM_FIRST + 30;
const LVM_SETITEMSTATE: UINT = LVM_FIRST + 43; const LVM_GETITEMSTATE: UINT = LVM_FIRST + 44;
const LVM_SETEXTENDEDLISTVIEWSTYLE: UINT = LVM_FIRST + 54;
const LVM_GETITEMW: UINT = LVM_FIRST + 75; const LVM_INSERTITEMW: UINT = LVM_FIRST + 77;
const LVM_INSERTCOLUMNW: UINT = LVM_FIRST + 97; const LVM_SETITEMTEXTW: UINT = LVM_FIRST + 116;
const PBM_SETRANGE32: UINT = 0x0406; const PBM_SETPOS: UINT = 0x0402;
const ILC_MASK: u32 = 1; const ILC_COLOR32: u32 = 0x0020;
const SHGFI_ICON: u32 = 0x0100; const SHGFI_SMALLICON: u32 = 1;
const SHGFI_USEFILEATTRIBUTES: u32 = 0x0010; const FILE_ATTRIBUTE_NORMAL: u32 = 0x80;
const WM_SIZE: UINT = 0x0005; const WM_CLOSE: UINT = 0x0010; const WM_DESTROY: UINT = 0x0002;
const WM_COMMAND: UINT = 0x0111; const WM_NOTIFY: UINT = 0x004E; const WM_SETFONT: UINT = 0x0030;
const WM_CTLCOLORSTATIC: UINT = 0x0138; const WM_DRAWITEM: UINT = 0x002B;
const BN_CLICKED: u32 = 0; const EN_CHANGE: u32 = 0x0100;
const NM_CLICK: i32 = -2; const NM_DBLCLK: i32 = -3; const LVN_KEYDOWN: i32 = -21;
const VK_SPACE: u16 = 0x20; const MB_YESNO: u32 = 4; const MB_ICONQUESTION: u32 = 0x20;
const IDYES: i32 = 6; const ID_NAV0: i32 = 100; const ID_CATALOG: i32 = 225; const ID_LIST: i32 = 300;
const COLOR_WINDOW: i32 = 5; const COLOR_BTNFACE: i32 = 15; const DI_NORMAL: u32 = 3;
const DT_SINGLELINE: u32 = 0x0020; const DT_VCENTER: u32 = 4; const DT_LEFT: u32 = 0;

#[derive(Clone, Copy)] #[repr(C)] struct POINT { x: i32, y: i32 }
#[derive(Clone, Copy)] #[repr(C)] struct RECT { left: i32, top: i32, right: i32, bottom: i32 }
#[repr(C)] struct MSG {
    hwnd: HWND, message: UINT, wParam: WPARAM, lParam: LPARAM,
    time: u32, pt: POINT, lPrivate: u32,
}
#[repr(C)] struct WNDCLASSEXW {
    cbSize: u32, style: u32, lpfnWndProc: WNDPROC, cbClsExtra: i32, cbWndExtra: i32,
    hInstance: HINSTANCE, hIcon: HICON, hCursor: HCURSOR, hbrBackground: HBRUSH,
    lpszMenuName: *const u16, lpszClassName: *const u16, hIconSm: HICON,
}
#[repr(C)] struct INITCOMMONCONTROLSEX { dwSize: u32, dwICC: u32 }
#[repr(C)] struct NMHDR { hwndFrom: HWND, idFrom: usize, code: i32 }
#[repr(C)] struct NMLVKEYDOWN { hdr: NMHDR, wVKey: u16, flags: u32 }
#[repr(C)] struct LVITEMW {
    mask: u32, iItem: i32, iSubItem: i32, state: u32, stateMask: u32,
    pszText: *mut u16, cchTextMax: i32, iImage: i32, lParam: LPARAM,
    iIndent: i32, iGroupId: i32, cColumns: u32, puColumns: *mut u32,
    piColFmt: *mut i32, iGroup: i32,
}
#[repr(C)] struct LVCOLUMNW {
    mask: u32, iSubItem: i32, fmt: i32, cx: i32,
    pszText: *mut u16, cchTextMax: i32, iImage: i32, iOrder: i32,
    cxMin: i32, cxDefault: i32, cxIdeal: i32,
}
#[repr(C)] struct SHFILEINFOW {
    hIcon: HICON, iIcon: i32, dwAttributes: u32,
    szDisplayName: [u16; 260], szTypeName: [u16; 80],
}
#[repr(C)] struct DRAWITEMSTRUCT {
    CtlType: u32, CtlID: u32, itemID: u32, itemAction: u32, itemState: u32,
    hwndItem: HWND, hDC: HDC, rcItem: RECT, itemData: usize,
}

#[link(name = "user32")]
#[link(name = "gdi32")]
#[link(name = "shell32")]
#[link(name = "comctl32")]
extern "system" {
    fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> u16;
    fn CreateWindowExW(dwExStyle: u32, lpClassName: *const u16, lpWindowName: *const u16,
        dwStyle: u32, x: i32, y: i32, nWidth: i32, nHeight: i32,
        hwndParent: HWND, hMenu: HMENU, hInstance: HINSTANCE, lpParam: *mut c_void) -> HWND;
    fn DefWindowProcW(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT;
    fn GetMessageW(lpMsg: *mut MSG, hwnd: HWND, wMin: UINT, wMax: UINT) -> BOOL;
    fn TranslateMessage(lpMsg: *const MSG) -> BOOL; fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    fn PostQuitMessage(nExitCode: i32); fn DestroyWindow(hwnd: HWND) -> BOOL;
    fn ShowWindow(hwnd: HWND, nCmdShow: i32) -> BOOL; fn UpdateWindow(hwnd: HWND) -> BOOL;
    fn MoveWindow(hwnd: HWND, x: i32, y: i32, w: i32, h: i32, bRepaint: BOOL) -> BOOL;
    fn GetClientRect(hwnd: HWND, lpRect: *mut RECT) -> BOOL;
    fn InvalidateRect(hwnd: HWND, lpRect: *const RECT, bErase: BOOL) -> BOOL;
    fn GetDlgItem(hDlg: HWND, nIDDlgItem: i32) -> HWND;
    fn SendMessageW(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT;
    fn SetWindowTextW(hwnd: HWND, lpString: *const u16) -> BOOL;
    fn GetWindowTextW(hwnd: HWND, lpString: *mut u16, nMaxCount: i32) -> i32;
    fn MessageBoxW(hwnd: HWND, lpText: *const u16, lpCaption: *const u16, uType: u32) -> i32;
    fn LoadIconW(hInstance: HINSTANCE, lpIconName: *const u16) -> HICON;
    fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const u16) -> HCURSOR;
    fn GetSystemMetrics(nIndex: i32) -> i32; fn GetModuleHandleW(lpModuleName: *const u16) -> HINSTANCE;
    fn InitCommonControlsEx(lpicc: *const INITCOMMONCONTROLSEX) -> BOOL;
    fn SHGetFileInfoW(pszPath: *const u16, dwAttr: u32, psfi: *mut SHFILEINFOW,
        cbFileInfo: u32, uFlags: u32) -> usize;
    fn ImageList_Create(cx: i32, cy: i32, flags: u32, cInitial: i32, cGrow: i32) -> *mut c_void;
    fn ImageList_Destroy(himl: *mut c_void) -> BOOL; fn DestroyIcon(hicon: HICON) -> BOOL;
    fn ImageList_Add(himl: *mut c_void, hbmImage: *mut c_void, hbmMask: *mut c_void) -> i32;
    fn ImageList_ReplaceIcon(himl: *mut c_void, i: i32, hicon: HICON) -> i32;
    fn CreateFontW(cHeight: i32, cWidth: i32, cEscapement: i32, cOrientation: i32,
        cWeight: i32, bItalic: u32, bUnderline: u32, bStrikeOut: u32, iCharSet: u32,
        iOutPrecision: u32, iClipPrecision: u32, iQuality: u32, iPitchAndFamily: u32,
        pszFaceName: *const u16) -> HFONT;
    fn DeleteObject(hObject: *mut c_void) -> BOOL;
    fn SelectObject(hdc: HDC, hObject: *mut c_void) -> *mut c_void;
    fn SetBkMode(hdc: HDC, mode: i32) -> i32; fn SetTextColor(hdc: HDC, color: COLORREF) -> COLORREF;
    fn CreateSolidBrush(color: COLORREF) -> HBRUSH;
    fn FillRect(hdc: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32; fn GetSysColor(nIndex: i32) -> u32;
    fn DrawTextW(hdc: HDC, lpString: *const u16, nCount: i32, lpRect: *mut RECT, uFormat: u32) -> i32;
    fn DrawIconEx(hdc: HDC, x: i32, y: i32, hIcon: HICON, cx: i32, cy: i32,
        istep: u32, hbr: HBRUSH, diFlags: u32) -> BOOL;
}

fn w(s: &str) -> Vec<u16> { let mut v: Vec<u16> = s.encode_utf16().collect(); v.push(0); v }
fn from_w(p: *const u16, max: usize) -> String {
    if p.is_null() || max == 0 { return String::new(); }
    unsafe {
        let mut n = 0;
        while n < max && *p.add(n) != 0 { n += 1; }
        String::from_utf16_lossy(std::slice::from_raw_parts(p, n))
    }
}
fn get_text(h: HWND) -> String {
    if h.is_null() { return String::new(); }
    let mut b = vec![0u16; 512];
    let n = unsafe { GetWindowTextW(h, b.as_mut_ptr(), b.len() as i32) };
    from_w(b.as_ptr(), (n as usize).min(b.len()))
}
fn set_text(h: HWND, s: &str) { if !h.is_null() { let t = w(s); unsafe { SetWindowTextW(h, t.as_ptr()) }; } }
fn show(h: HWND, yes: bool) { if !h.is_null() { unsafe { ShowWindow(h, if yes { 5 } else { 0 }) }; } }
fn dlg(h: HWND, id: i32) -> HWND { unsafe { GetDlgItem(h, id) } }
fn send(h: HWND, m: UINT, wp: usize, lp: isize) -> LRESULT {
    if h.is_null() { 0 } else { unsafe { SendMessageW(h, m, wp, lp) } }
}
fn state_img(on: bool) -> u32 { if on { 0x2000 } else { 0x1000 } }

const NAV: [(&str, &str, &str); 11] = [
    ("computer", "Обзор системы", "Бесплатный аналог Reg Organizer — нативное приложение"),
    ("preferences-desktop", "Автозагрузка", "Программы, запускающиеся при входе в систему"),
    ("user-trash", "Очистка мусора", "Кэш, миниатюры, корзина и временные файлы"),
    ("applications-system", "Программы и пакеты", "Полное удаление программ Windows"),
    ("system-run", "Службы", "Управление службами Windows"),
    ("preferences-system", "Настройки системы", "Параметры Проводника и оформления Windows"),
    ("utilities-terminal", "Окружение", "Переменные текущего сеанса"),
    ("security-high", "Антивирус", "Встроенный антивирус без рекламы и внешних программ"),
    ("preferences-system", "Реестр и настройки", "Просмотр/правка, экспорт и импорт, битые ссылки"),
    ("edit-copy", "Файлы: дубликаты", "Поиск копий и крупных файлов"),
    ("system-run", "Процессы", "Диспетчер процессов"),
];
const TOOLS: [(i32, &str, i32, &[usize]); 22] = [
    (210, "", 200, &[1, 3, 4, 6, 8]),
    (211, "Найти", 72, &[1, 3, 4, 6, 8]),
    (212, "Обновить", 88, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]),
    (213, "Обновить каталог", 140, &[0, 1, 2, 3, 4, 5, 6]),
    (214, "Сканировать", 105, &[2]),
    (215, "Очистить выбранное", 160, &[2]),
    (216, "Удалить", 80, &[3]),
    (217, "Пуск", 70, &[4]),
    (218, "Остановить", 95, &[4]),
    (219, "Перезапуск", 105, &[4]),
    (221, "", 140, &[]),
    (220, "Применить", 90, &[]),
    (222, "Быстрая проверка", 155, &[7]),
    (223, "Полная проверка", 125, &[7]),
    (224, "Обновить базы", 120, &[7]),
    (226, "", 260, &[8, 9]),
    (227, "Экспорт", 85, &[8]), (228, "Импорт", 85, &[8]), (229, "Проверить ссылки", 135, &[8]),
    (230, "Сканировать", 105, &[9]), (231, "Удалить копии", 120, &[9]), (232, "Завершить", 100, &[10]),
];

struct State {
    hwnd: HWND, list: HWND, status: HWND, brand: HWND,
    title: HWND, subtitle: HWND, value: HWND,
    nav: [HWND; 11], nav_icons: [HICON; 11],
    bar_mem: HWND, bar_disk: HWND, lbl_mem: HWND, lbl_disk: HWND,
    il: *mut c_void, font: HFONT, br_side: HBRUSH, br_sel: HBRUSH,
    icons: Vec<(String, i32)>,
    rows: Vec<Row>, page: usize, msg: String, pending_id: String,
}
static mut ST: *mut State = null_mut();
fn st<'a>() -> Option<&'a mut State> { unsafe { if ST.is_null() { None } else { Some(&mut *ST) } } }

fn icon_key(r: &Row) -> String {
    let ic = r.icon.to_lowercase();
    if ic.contains(':') || ic.contains('\\') || ic.contains('/') { return ic; }
    if ic.contains("trash") || ic.contains("clean") { "C:\\x.trash".into() }
    else if ic.contains("terminal") || ic.contains("env") { "C:\\x.cmd".into() }
    else if ic.contains("preferences") || ic.contains("tweak") { "C:\\x.cpl".into() }
    else if ic.contains("service") || ic.contains("system-run") { "C:\\x.dll".into() }
    else if ic.contains("package") || ic.contains("applications") { "C:\\x.exe".into() }
    else { "C:\\x.txt".into() }
}
fn shell_icon(key: &str) -> HICON {
    let mut info: SHFILEINFOW = unsafe { std::mem::zeroed() };
    let path = w(key);
    let r = unsafe { SHGetFileInfoW(path.as_ptr(), FILE_ATTRIBUTE_NORMAL, &mut info,
        size_of::<SHFILEINFOW>() as u32, SHGFI_ICON | SHGFI_SMALLICON | SHGFI_USEFILEATTRIBUTES) };
    if r != 0 && !info.hIcon.is_null() { return info.hIcon; }
    unsafe { LoadIconW(null_mut(), 32516usize as *const u16) } // IDI_INFORMATION
}
/// Кэш 16x16-иконок в ImageList; при переполнении позиция переиспользуется через ReplaceIcon.
fn icon_index(s: &mut State, r: &Row) -> i32 {
    let key = icon_key(r);
    if let Some((_, idx)) = s.icons.iter().find(|(k, _)| *k == key) { return *idx; }
    let hicon = shell_icon(&key);
    let idx = if s.icons.len() < 64 {
        let i = unsafe { ImageList_ReplaceIcon(s.il, -1, hicon) };
        if i >= 0 { s.icons.push((key, i)); }
        i
    } else {
        let i = (s.icons.len() % 64) as i32;
        unsafe { ImageList_ReplaceIcon(s.il, i, hicon) };
        if let Some(slot) = s.icons.iter_mut().find(|(_, x)| *x == i) { slot.0 = key; }
        i
    };
    unsafe { DestroyIcon(hicon) };
    if idx >= 0 { idx } else { 0 }
}
fn nav_icon(name: &str) -> HICON {
    shell_icon(match name {
        "computer" => "C:\\x.dll",
        "preferences-desktop" => "C:\\x.cpl",
        "user-trash" => "C:\\x.trash",
        "applications-system" => "C:\\x.exe",
        "system-run" => "C:\\x.dll",
        "preferences-system" => "C:\\x.cpl",
        _ => "C:\\x.cmd",
    })
}

fn mk(hwnd: HWND, cls: &str, txt: &str, id: i32, style: u32, ex: u32, font: HFONT) -> HWND {
    let c = w(cls); let t = w(txt);
    let h = unsafe { CreateWindowExW(ex, c.as_ptr(), t.as_ptr(),
        WS_CHILD | WS_VISIBLE | style, 0, 0, 10, 10, hwnd,
        id as usize as *mut c_void, GetModuleHandleW(null()), null_mut()) };
    if !h.is_null() && !font.is_null() { send(h, WM_SETFONT, font as usize, 1); }
    h
}
fn create_controls(s: &mut State) {
    let h = s.hwnd; let f = s.font;
    s.brand = mk(h, "STATIC", "Lin Organizer\nбесплатный аналог Reg Organizer", 90, 0, 0, f);
    for i in 0..11 {
        s.nav[i] = mk(h, "BUTTON", NAV[i].1, ID_NAV0 + i as i32, BS_OWNERDRAW | WS_TABSTOP, 0, f);
        s.nav_icons[i] = nav_icon(NAV[i].0);
    }
    mk(h, "BUTTON", "Обновить каталог", ID_CATALOG, WS_TABSTOP, 0, f);
    s.title = mk(h, "STATIC", NAV[0].1, 200, 0, 0, f);
    s.subtitle = mk(h, "STATIC", NAV[0].2, 201, 0, 0, f);
    for &(id, txt, _, _) in &TOOLS {
        let cls = if id == 210 || id == 221 || id == 226 { "EDIT" } else { "BUTTON" };
        let sty = if cls == "EDIT" { WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL } else { WS_TABSTOP };
        let ex = if cls == "EDIT" { WS_EX_CLIENTEDGE } else { 0 };
        mk(h, cls, txt, id, sty, ex, f);
    }
    s.value = dlg(h, 221);
    s.lbl_mem = mk(h, "STATIC", "", 401, 0, 0, f);
    s.bar_mem = mk(h, "msctls_progress32", "", 402, WS_BORDER, 0, f);
    s.lbl_disk = mk(h, "STATIC", "", 403, 0, 0, f);
    s.bar_disk = mk(h, "msctls_progress32", "", 404, WS_BORDER, 0, f);
    s.list = mk(h, "SysListView32", "", ID_LIST,
        WS_BORDER | WS_TABSTOP | WS_VSCROLL | LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS,
        WS_EX_CLIENTEDGE, f);
    s.status = mk(h, "STATIC", "", 500, 0, 0, f);
    let cols = ["Название", "Описание", "Сведения", "Метка"];
    for (i, name) in cols.iter().enumerate() {
        let mut t = w(name);
        let mut c: LVCOLUMNW = unsafe { std::mem::zeroed() };
        c.mask = LVCF_FMT | LVCF_WIDTH | LVCF_TEXT | LVCF_SUBITEM;
        c.fmt = LVCFMT_LEFT; c.cx = 120; c.pszText = t.as_mut_ptr(); c.iSubItem = i as i32;
        send(s.list, LVM_INSERTCOLUMNW, i as usize, &c as *const LVCOLUMNW as isize);
    }
    send(s.list, LVM_SETIMAGELIST, 1, s.il as isize); // LVSIL_SMALL = 1
}

fn layout(s: &mut State) {
    let mut rc: RECT = unsafe { std::mem::zeroed() };
    if unsafe { GetClientRect(s.hwnd, &mut rc) } == 0 { return; }
    let cw = rc.right.max(100); let ch = rc.bottom.max(100);
    let sx = 220; let cx = sx + 8; let avail = (cw - sx - 16).max(100);
    let mv = |h: HWND, x: i32, y: i32, w: i32, ht: i32| {
        if !h.is_null() { unsafe { MoveWindow(h, x, y, w.max(1), ht.max(1), 1) }; }
    };
    mv(s.brand, 10, 12, 200, 50);
    for i in 0..11 { mv(s.nav[i], 10, 60 + (i as i32) * 36, 200, 32); }
    mv(dlg(s.hwnd, ID_CATALOG), 10, 468, 200, 34);
    mv(s.title, cx, 10, avail, 30);
    mv(s.subtitle, cx, 40, avail, 20);
    let mut tx = cx; let mut ty = 68;
    for &(id, _, wid, pages) in &TOOLS {
        let vis = if id == 221 { !s.pending_id.is_empty() } else { pages.contains(&s.page) };
        let h = dlg(s.hwnd, id);
        show(h, vis);
        if vis {
            if tx + wid > cw - 8 && tx > cx { tx = cx; ty += 32; }
            mv(h, tx, ty, wid, 26);
            tx += wid + 6;
        }
    }
    let mut ly = ty + 32;
    let split = avail / 2;
    let ov = s.page == 0;
    for h in [s.lbl_mem, s.bar_mem, s.lbl_disk, s.bar_disk] { show(h, ov); }
    if ov {
        mv(s.lbl_mem, cx, ly, split - 6, 18);
        mv(s.bar_mem, cx, ly + 20, split - 6, 16);
        mv(s.lbl_disk, cx + split + 6, ly, split - 6, 18);
        mv(s.bar_disk, cx + split + 6, ly + 20, split - 6, 16);
        ly += 44;
    }
    let sy = ch - 30;
    mv(s.list, cx, ly, avail, sy - ly - 6);
    mv(s.status, 0, sy, cw, 30);
    let widths = [avail * 26 / 100, avail * 34 / 100, avail * 24 / 100, avail * 16 / 100];
    for (i, &wpx) in widths.iter().enumerate() {
        send(s.list, LVM_SETCOLUMNWIDTH, i as usize, wpx as isize);
    }
}

fn set_status(s: &mut State) {
    let page = NAV.get(s.page).map(|x| x.1).unwrap_or("");
    let n = s.rows.len();
    let text = if s.msg.is_empty() {
        format!("{} • записей: {}", page, n)
    } else {
        format!("{} • {}: {}", s.msg, page, n)
    };
    set_text(s.status, &text);
}
fn message(s: &mut State, m: &str) { s.msg = m.to_string(); set_status(s); }
fn confirm(hwnd: HWND, txt: &str) -> bool {
    let t = w(txt); let c = w("Lin Organizer — подтверждение");
    unsafe { MessageBoxW(hwnd, t.as_ptr(), c.as_ptr(), MB_YESNO | MB_ICONQUESTION) == IDYES }
}

fn lv_set_text(lv: HWND, row: i32, col: i32, s: &str) {
    let mut txt = w(s);
    let mut it: LVITEMW = unsafe { std::mem::zeroed() };
    it.iItem = row; it.iSubItem = col; it.pszText = txt.as_mut_ptr();
    send(lv, LVM_SETITEMTEXTW, row as usize, &it as *const LVITEMW as isize);
}
fn fill_list(s: &mut State, rows: &[Row], filter: &str, checkboxes: bool) {
    let lv = s.list;
    send(lv, LVM_DELETEALLITEMS, 0, 0);
    let ex = LVS_EX_FULLROWSELECT | LVS_EX_GRIDLINES | LVS_EX_DOUBLEBUFFER
        | if checkboxes { LVS_EX_CHECKBOXES } else { 0 };
    send(lv, LVM_SETEXTENDEDLISTVIEWSTYLE, 0, ex as isize);
    let q = filter.trim().to_lowercase();
    for (ri, r) in rows.iter().enumerate() {
        if !q.is_empty() && !format!("{} {} {} {}", r.title, r.desc, r.meta, r.badge).to_lowercase().contains(&q) { continue; }
        let img = icon_index(s, r);
        let mut txt = w(&r.title);
        let mut it: LVITEMW = unsafe { std::mem::zeroed() };
        it.mask = LVIF_TEXT | LVIF_IMAGE;
        it.iItem = ri as i32; it.pszText = txt.as_mut_ptr(); it.iImage = img;
        it.lParam = (ri + 1) as isize;
        let idx = send(lv, LVM_INSERTITEMW, 0, &it as *const LVITEMW as isize);
        if idx < 0 { continue; }
        let i = idx as i32;
        lv_set_text(lv, i, 1, &r.desc);
        lv_set_text(lv, i, 2, &r.meta);
        lv_set_text(lv, i, 3, &r.badge);
        if checkboxes {
            let mut st: LVITEMW = unsafe { std::mem::zeroed() };
            st.stateMask = LVIS_STATEIMAGEMASK; st.state = state_img(r.enabled);
            send(lv, LVM_SETITEMSTATE, i as usize, &st as *const LVITEMW as isize);
        }
    }
}
fn row_at(s: &State, item: i32) -> Option<&Row> {
    if item < 0 { return None; }
    let mut it: LVITEMW = unsafe { std::mem::zeroed() };
    it.iItem = item;
    send(s.list, LVM_GETITEMW, item as usize, &mut it as *mut LVITEMW as isize);
    let ri = (it.lParam - 1) as usize;
    if it.lParam <= 0 { s.rows.get(item as usize) } else { s.rows.get(ri) }
}
fn selected(s: &State) -> Option<(i32, &Row)> {
    let i = send(s.list, LVM_GETNEXTITEM, usize::MAX, LVNI_SELECTED as isize) as i32;
    if i < 0 { return None; }
    row_at(s, i).map(|r| (i, r))
}
fn item_checked(lv: HWND, i: i32) -> bool {
    let st = send(lv, LVM_GETITEMSTATE, i as usize, LVIS_STATEIMAGEMASK as isize) as u32;
    (st & LVIS_STATEIMAGEMASK) == 0x2000
}
fn flip_check(lv: HWND, i: i32) {
    if i < 0 { return; }
    let mut it: LVITEMW = unsafe { std::mem::zeroed() };
    it.stateMask = LVIS_STATEIMAGEMASK;
    it.state = state_img(!item_checked(lv, i));
    send(lv, LVM_SETITEMSTATE, i as usize, &it as *const LVITEMW as isize);
}
fn checked_keys(s: &State) -> Vec<String> {
    let n = send(s.list, 0x1004, 0, 0) as i32; // LVM_GETITEMCOUNT
    (0..n.max(0)).filter(|&i| item_checked(s.list, i))
        .filter_map(|i| row_at(s, i).map(|r| r.id.clone())).collect()
}
fn act_msg(action: &str, id: &str, arg: &str) -> String {
    let (ok, msg) = model::act(action, id, arg);
    format!("{}: {}", if ok { "Готово" } else { "Ошибка" }, msg.replace('\n', " "))
}

fn overview_rows(s: &SysInfo) -> Vec<Row> {
    let used_mb = s.mem_total_mb.saturating_sub(s.mem_avail_mb);
    let mem_pct = if s.mem_total_mb > 0 { (used_mb * 100 / s.mem_total_mb).min(100) } else { 0 };
    let info = |title: &str, desc: &str, meta: &str, badge: &str| Row {
        id: String::new(), title: title.into(), desc: desc.into(), meta: meta.into(),
        badge: badge.into(), icon: "computer".into(), enabled: false, kind: "info".into(),
    };
    vec![
        info("Операционная система", &s.os, &s.kernel, &s.arch),
        info("Имя хоста", &s.host, &format!("Пользователь: {}", s.user), &s.desktop),
        info("Время работы", &s.uptime, "Сведения о сеансе", ""),
        info("Установлено программ", &s.packages.to_string(), "реестр / winget / Store", ""),
        info("Оперативная память", &format!("{} / {}", crate::fmt_size(used_mb.saturating_mul(1048576)),
            crate::fmt_size(s.mem_total_mb.saturating_mul(1048576))),
            &format!("Доступно: {}", crate::fmt_size(s.mem_avail_mb.saturating_mul(1048576))), &format!("{}%", mem_pct)),
        info("Диск", &s.disk, "Использование диска", &format!("{}%", s.disk_pct.min(100))),
        info("Бесплатный аналог Reg Organizer", "Автозагрузка, полное удаление программ, очистка, службы и настройки.", "", ""),
    ]
}

fn render(s: &mut State) {
    let page = s.page.min(6);
    s.page = page;
    show(s.title, true); show(s.subtitle, true);
    set_text(s.title, NAV[page].1);
    set_text(s.subtitle, NAV[page].2);
    for i in 0..8 {
        unsafe { InvalidateRect(s.nav[i], null(), 1) };
    }
    let search = get_text(dlg(s.hwnd, 210)).trim().to_lowercase();
    let rows: Vec<Row> = match page {
        0 => { let sys = model::system();
            let used = sys.mem_total_mb.saturating_sub(sys.mem_avail_mb);
            let mp = if sys.mem_total_mb > 0 { (used * 100 / sys.mem_total_mb).min(100) } else { 0 };
            let dp = sys.disk_pct.min(100);
            set_text(s.lbl_mem, &format!("ОЗУ: {} / {} ({}%)", crate::fmt_size(used.saturating_mul(1048576)),
                crate::fmt_size(sys.mem_total_mb.saturating_mul(1048576)), mp));
            set_text(s.lbl_disk, &format!("Диск: {} ({}%)", sys.disk, dp));
            send(s.bar_mem, PBM_SETRANGE32, 0, 100);
            send(s.bar_disk, PBM_SETRANGE32, 0, 100);
            send(s.bar_mem, PBM_SETPOS, mp as usize, 0);
            send(s.bar_disk, PBM_SETPOS, dp as usize, 0);
            overview_rows(&sys)
        }
        1 => model::autostart(),
        2 => model::junk(),
        3 => { let q = get_text(dlg(s.hwnd, 210)); model::packages(&q) }
        4 => model::services(),
        5 => model::tweaks(),
        7 => model::antivirus(),
        8 => model::registry(&get_text(dlg(s.hwnd, 210))),
        9 => {
            let dir = get_text(dlg(s.hwnd, 226));
            model::file_scan(if dir.trim().is_empty() { "." } else { &dir })
        }
        10 => model::processes(),
        _ => model::env(),
    };
    let q = match page { 1 | 4 | 6 | 8 => search.as_str(), _ => "" };
    fill_list(s, &rows, q, page == 2);
    s.rows = rows;
    layout(s);
    set_status(s);
}

fn toggle_row(s: &mut State, item: i32) {
    let Some(r) = row_at(s, item) else { return; };
    let (id, kind, badge, enabled, desc) = (r.id.clone(), r.kind.clone(), r.badge.clone(), r.enabled, r.desc.clone());
    match kind.as_str() {
        "toggle" => {
            let arg = format!("{}|{}", if enabled { "0" } else { "1" }, kind);
            let msg = act_msg("autostart_toggle", &id, &arg);
            message(s, &msg); render(s);
        }
        "check" => { flip_check(s.list, item); }
        "tweak_bool" => {
            let msg = act_msg("tweak_set", &id, if enabled { "false" } else { "true" });
            message(s, &msg); render(s);
        }
        "registry_set" => {
            s.pending_id = id;
            set_text(s.value, &desc);
            message(s, "Измените значение и нажмите «Применить»");
            layout(s);
        }
        "tweak_str" => {
            s.pending_id = id;
            set_text(s.value, &badge);
            message(s, "Измените значение и нажмите «Применить» (true / false / число)");
            layout(s);
        }
        "remove" => remove_selected(s),
        "service" => service_cmd(s, if enabled { "stop" } else { "start" }),
        _ => {}
    }
}
fn remove_selected(s: &mut State) {
    let Some((_, r)) = selected(s) else { message(s, "Выберите программу в списке"); return; };
    if !confirm(s.hwnd, &format!("Полностью удалить «{}» вместе с конфигурацией? Потребуется подтверждение прав администратора.", r.title)) { return; }
    let msg = act_msg("package_remove", &r.id, "");
    message(s, &msg); render(s);
}
fn service_cmd(s: &mut State, cmd: &str) {
    let Some((_, r)) = selected(s) else { message(s, "Выберите службу в списке"); return; };
    if cmd == "stop" || cmd == "restart" {
        if !confirm(s.hwnd, &format!("{} службу «{}»? Потребуется подтверждение прав администратора.", cmd, r.title)) { return; }
    }
    let msg = act_msg("service_action", &r.id, cmd);
    message(s, &msg); render(s);
}
fn clean_selected(s: &mut State) {
    let keys = checked_keys(s);
    if keys.is_empty() { message(s, "Выберите категории для очистки"); return; }
    if !confirm(s.hwnd, &format!("Очистить выбранные категории ({})? Файлы будут удалены без восстановления.", keys.len())) { return; }
    let msg = act_msg("junk_clean", &keys.join(","), "");
    message(s, &msg); render(s);
}
fn apply_tweak(s: &mut State) {
    if s.pending_id.is_empty() { return; }
    let v = get_text(s.value).trim().to_string();
    let (action, arg) = if s.page == 8 {
        ("registry_set", v.clone())
    } else {
        let a = if v.eq_ignore_ascii_case("true") || v.eq_ignore_ascii_case("false") { v }
                else { format!("'{}'", v.replace('\'', "")) };
        ("tweak_set", a)
    };
    let msg = act_msg(action, &s.pending_id, &arg);
    s.pending_id.clear();
    message(s, &msg); render(s);
}
fn catalog_refresh(s: &mut State) {
    message(s, "Обновление каталога описаний и иконок…");
    let msg = act_msg("catalog_refresh", "", "");
    message(s, &msg); render(s);
}
fn on_command(s: &mut State, id: i32, code: u32) {
    if (100..=110).contains(&id) && code == BN_CLICKED {
        s.page = (id - ID_NAV0) as usize;
        s.pending_id.clear(); s.msg.clear();
        render(s); return;
    }
    if code == EN_CHANGE && id == 210 && matches!(s.page, 1 | 3 | 4 | 6 | 8) {
        let q = get_text(dlg(s.hwnd, 210));
        let rows = s.rows.clone();
        fill_list(s, &rows, if s.page == 3 { "" } else { &q }, false);
        set_status(s); return;
    }
    if code != BN_CLICKED { return; }
    match id {
        ID_CATALOG | 213 => catalog_refresh(s),
        211 => render(s),
        212 => { let msg = s.msg.clone(); render(s); message(s, if msg.is_empty() { "Данные обновлены" } else { &msg }); }
        214 => { render(s); message(s, "Сканирование завершено"); }
        215 => clean_selected(s),
        216 => remove_selected(s),
        217 => service_cmd(s, "start"),
        218 => service_cmd(s, "stop"),
        219 => service_cmd(s, "restart"),
        220 => apply_tweak(s),
        222 => { let m = act_msg("antivirus_scan", "", "quick"); message(s, &m); render(s); }
        223 => { let m = act_msg("antivirus_scan", "", "full"); message(s, &m); render(s); }
        224 => { let m = act_msg("antivirus_update", "", ""); message(s, &m); render(s); }
        227 => { let p = get_text(dlg(s.hwnd, 226)); let m = act_msg("registry_export", "", &p); message(s, &m); }
        228 => { if confirm(s.hwnd, "Восстановить реестр/настройки из файла?") { let p = get_text(dlg(s.hwnd, 226)); let m = act_msg("registry_import", "", &p); message(s, &m); render(s); } }
        229 => { let m = act_msg("reg_check", "", ""); message(s, &m); render(s); }
        230 => { render(s); message(s, "Поиск дубликатов завершён"); }
        231 => {
            let keys = checked_keys(s);
            if keys.is_empty() { message(s, "Выберите лишние копии"); }
            else if confirm(s.hwnd, &format!("Удалить {} копий? Оригиналы останутся.", keys.len())) {
                let m = act_msg("files_delete", &keys.join(","), ""); message(s, &m); render(s);
            }
        }
        232 => { if let Some((_, r)) = selected(s) { if confirm(s.hwnd, &format!("Завершить процесс {}?", r.id)) { let m = act_msg("process_kill", &r.id, ""); message(s, &m); render(s); } } }
        _ => {}
    }
}
/// Возвращает 1, если уведомление обработано (подавляет стандартное действие ListView).
fn on_notify(s: &mut State, lp: LPARAM) -> LRESULT {
    let nm = lp as *const NMHDR;
    if nm.is_null() { return 0; }
    let code = unsafe { (*nm).code };
    if unsafe { (*nm).idFrom } != ID_LIST as usize { return 0; }
    if code == NM_CLICK {
        if let Some(title) = selected(s).map(|(_, r)| r.title.clone()) { message(s, &title); }
    } else if code == NM_DBLCLK || code == LVN_KEYDOWN {
        if code == LVN_KEYDOWN {
            let kd = lp as *const NMLVKEYDOWN;
            if kd.is_null() || unsafe { (*kd).wVKey } != VK_SPACE { return 0; }
        }
        if let Some((i, _)) = selected(s) { toggle_row(s, i); return 1; }
    }
    0
}
fn on_draw_item(lp: LPARAM) {
    let di = lp as *const DRAWITEMSTRUCT;
    if di.is_null() || unsafe { (*di).CtlType } != 1 { return; }
    let id = unsafe { (*di).CtlID } as i32;
    if !(100..=110).contains(&id) { return; }
    let i = (id - ID_NAV0) as usize;
    let s = match st() { Some(s) => s, None => return };
    let hdc = unsafe { (*di).hDC };
    let mut rc = unsafe { (*di).rcItem };
    let active = s.page == i;
    let br = if active { s.br_sel } else { unsafe { CreateSolidBrush(GetSysColor(COLOR_BTNFACE)) } };
    unsafe { FillRect(hdc, &rc, br) };
    if !active { unsafe { DeleteObject(br as *mut c_void) }; }
    if !s.nav_icons[i].is_null() {
        unsafe { DrawIconEx(hdc, rc.left + 8, rc.top + (rc.bottom - rc.top - 16) / 2,
            s.nav_icons[i], 16, 16, 0, null_mut(), DI_NORMAL) };
    }
    rc.left += 32;
    let t = w(NAV[i].1);
    let old = unsafe { SelectObject(hdc, s.font as *mut c_void) };
    unsafe {
        SetBkMode(hdc, 1); // TRANSPARENT
        SetTextColor(hdc, if active { 0x5A_2E_10 } else { 0x00_20_20 });
        DrawTextW(hdc, t.as_ptr(), -1, &mut rc, DT_LEFT | DT_SINGLELINE | DT_VCENTER);
        SelectObject(hdc, old);
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        match msg {
            WM_COMMAND => { if let Some(s) = st() { on_command(s, (wp & 0xffff) as i32, ((wp >> 16) & 0xffff) as u32); } 0 }
            WM_NOTIFY => if let Some(s) = st() { on_notify(s, lp) } else { 0 },
            WM_DRAWITEM => { on_draw_item(lp); 0 }
            WM_CTLCOLORSTATIC => {
                if let Some(s) = st() {
                    unsafe { SetBkMode(wp as HDC, 1) };
                    if lp as HWND == s.brand { return s.br_side as LRESULT; }
                }
                0
            }
            WM_SIZE => { if let Some(s) = st() { layout(s); } 0 }
            WM_CLOSE => { if !hwnd.is_null() { DestroyWindow(hwnd); } 0 }
            WM_DESTROY => { PostQuitMessage(0); 0 }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }));
    res.unwrap_or_else(|_| DefWindowProcW(hwnd, msg, wp, lp))
}

pub fn run() {
    unsafe {
        InitCommonControlsEx(&INITCOMMONCONTROLSEX { dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32, dwICC: 0x21 });
        let cls = w("LinOrganizerWin32");
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32, style: 0, lpfnWndProc: wndproc,
            cbClsExtra: 0, cbWndExtra: 0, hInstance: GetModuleHandleW(null()),
            hIcon: LoadIconW(null_mut(), 32512usize as *const u16), // IDI_APPLICATION
            hCursor: LoadCursorW(null_mut(), 32512usize as *const u16), // IDC_ARROW
            hbrBackground: (COLOR_WINDOW + 1) as usize as HBRUSH,
            lpszMenuName: null(), lpszClassName: cls.as_ptr(),
            hIconSm: LoadIconW(null_mut(), 32512usize as *const u16),
        };
        RegisterClassExW(&wc);
        let sw = GetSystemMetrics(0).max(900); let sh = GetSystemMetrics(1).max(620);
        let ww = (sw * 85 / 100).min(1280); let wh = (sh * 85 / 100).min(840);
        let mut s = Box::new(State {
            hwnd: null_mut(), list: null_mut(), status: null_mut(), brand: null_mut(),
            title: null_mut(), subtitle: null_mut(), value: null_mut(),
            nav: [null_mut(); 11], nav_icons: [null_mut(); 11],
            bar_mem: null_mut(), bar_disk: null_mut(), lbl_mem: null_mut(), lbl_disk: null_mut(),
            il: ImageList_Create(16, 16, ILC_COLOR32 | ILC_MASK, 8, 16),
            font: CreateFontW(-14, 0, 0, 0, 400, 0, 0, 0, 204, 0, 0, 5, 0, w("Segoe UI").as_ptr()),
            br_side: CreateSolidBrush(0xF8_F4_F0), br_sel: CreateSolidBrush(0xE8_D0_B0),
            icons: Vec::new(), rows: Vec::new(), page: 0, msg: String::new(), pending_id: String::new(),
        });
        ST = &mut *s as *mut State;
        let title = w("Lin Organizer — бесплатный аналог Reg Organizer");
        s.hwnd = CreateWindowExW(0, cls.as_ptr(), title.as_ptr(), WS_OVERLAPPEDWINDOW,
            (sw - ww) / 2, (sh - wh) / 2, ww, wh, null_mut(), null_mut(), GetModuleHandleW(null()), null_mut());
        if s.hwnd.is_null() { ST = null_mut(); return; }
        create_controls(&mut s);
        render(&mut s);
        ShowWindow(s.hwnd, 3); UpdateWindow(s.hwnd);
        let mut m: MSG = std::mem::zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            TranslateMessage(&m); DispatchMessageW(&m);
        }
        for &ic in &s.nav_icons { if !ic.is_null() { DestroyIcon(ic); } }
        if !s.il.is_null() { ImageList_Destroy(s.il); }
        if !s.font.is_null() { DeleteObject(s.font as *mut c_void); }
        if !s.br_side.is_null() { DeleteObject(s.br_side as *mut c_void); }
        if !s.br_sel.is_null() { DeleteObject(s.br_sel as *mut c_void); }
        ST = null_mut();
    }
}
