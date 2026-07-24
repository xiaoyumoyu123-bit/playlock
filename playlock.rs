#![windows_subsystem = "windows"]
//! PlayLock：登录后的互动锁屏覆盖层，不替代 Windows 登录认证。

use std::ffi::c_void;
use std::ptr::{null, null_mut};

type Hwnd = isize;
type Hinstance = isize;
type Hdc = isize;
type Hgdobj = isize;
type Lresult = isize;
type Wparam = usize;
type Lparam = isize;

const WM_CREATE: u32 = 0x0001;
const WM_DESTROY: u32 = 0x0002;
const WM_COMMAND: u32 = 0x0111;
const WM_TIMER: u32 = 0x0113;
const WM_PAINT: u32 = 0x000F;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WS_VISIBLE: u32 = 0x10000000;
const WS_CHILD: u32 = 0x40000000;
const WS_POPUP: u32 = 0x80000000;
const WS_CAPTION: u32 = 0x00C00000;
const WS_SYSMENU: u32 = 0x00080000;
const WS_THICKFRAME: u32 = 0x00040000;
const WS_MINIMIZEBOX: u32 = 0x00020000;
const WS_MAXIMIZEBOX: u32 = 0x00010000;
const WS_TABSTOP: u32 = 0x00010000;
const SW_HIDE: i32 = 0;
const SW_SHOW: i32 = 5;
const SM_CXSCREEN: i32 = 0;
const SM_CYSCREEN: i32 = 1;
const TRANSPARENT: i32 = 1;
const DT_CENTER: u32 = 0x0001;
const DT_VCENTER: u32 = 0x0004;
const DT_SINGLELINE: u32 = 0x0020;
const MB_ICONINFORMATION: u32 = 0x40;
const MB_ICONERROR: u32 = 0x10;
const OFN_FILEMUSTEXIST: u32 = 0x00001000;
const OFN_PATHMUSTEXIST: u32 = 0x00000800;
const SRCCOPY: u32 = 0x00CC0020;
const MAX_STEPS: usize = 12;

#[repr(C)] struct WndClass { style: u32, proc: Option<unsafe extern "system" fn(Hwnd, u32, Wparam, Lparam) -> Lresult>, cls_extra: i32, wnd_extra: i32, instance: Hinstance, icon: isize, cursor: isize, background: isize, menu_name: *const u16, class_name: *const u16 }
#[repr(C)] struct Point { x: i32, y: i32 }
#[repr(C)] struct Msg { hwnd: Hwnd, message: u32, wparam: Wparam, lparam: Lparam, time: u32, pt: Point, private: u32 }
#[repr(C)] #[derive(Clone, Copy)] struct Rect { left: i32, top: i32, right: i32, bottom: i32 }
#[repr(C)] struct PaintStruct { hdc: Hdc, erase: i32, paint: Rect, restore: i32, inc_update: i32, reserved: [u8; 32] }
#[repr(C)] struct OpenFileName { size: u32, owner: Hwnd, instance: Hinstance, filter: *const u16, custom_filter: *mut u16, max_custom_filter: u32, filter_index: u32, file: *mut u16, max_file: u32, file_title: *mut u16, max_file_title: u32, initial_dir: *const u16, title: *const u16, flags: u32, file_offset: u16, file_extension: u16, def_ext: *const u16, custom_data: usize, hook: *mut c_void, template_name: *const u16, reserved: *mut c_void, reserved_dword: u32, flags_ex: u32 }
#[repr(C)] struct GdiplusInput { version: u32, callback: *mut c_void, suppress_background_thread: i32, suppress_external_codecs: i32 }

#[link(name = "user32")] extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Hinstance;
    fn RegisterClassW(class: *const WndClass) -> u16;
    fn CreateWindowExW(ex: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: Hwnd, menu: isize, instance: Hinstance, param: *mut c_void) -> Hwnd;
    fn DefWindowProcW(hwnd: Hwnd, msg: u32, wp: Wparam, lp: Lparam) -> Lresult;
    fn ShowWindow(hwnd: Hwnd, command: i32) -> i32;
    fn UpdateWindow(hwnd: Hwnd) -> i32;
    fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> Lresult;
    fn PostQuitMessage(code: i32);
    fn GetSystemMetrics(index: i32) -> i32;
    fn SetTimer(hwnd: Hwnd, id: usize, delay: u32, callback: *const c_void) -> usize;
    fn KillTimer(hwnd: Hwnd, id: usize) -> i32;
    fn DestroyWindow(hwnd: Hwnd) -> i32;
    fn InvalidateRect(hwnd: Hwnd, rect: *const Rect, erase: i32) -> i32;
    fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
    fn BeginPaint(hwnd: Hwnd, ps: *mut PaintStruct) -> Hdc;
    fn EndPaint(hwnd: Hwnd, ps: *const PaintStruct) -> i32;
    fn FillRect(hdc: Hdc, rect: *const Rect, brush: Hgdobj) -> i32;
    fn DrawTextW(hdc: Hdc, text: *const u16, count: i32, rect: *mut Rect, flags: u32) -> i32;
    fn SetTextColor(hdc: Hdc, color: u32) -> u32;
    fn SetBkMode(hdc: Hdc, mode: i32) -> i32;
    fn SetWindowTextW(hwnd: Hwnd, text: *const u16) -> i32;
    fn MessageBoxW(hwnd: Hwnd, text: *const u16, caption: *const u16, kind: u32) -> i32;
}
#[link(name = "gdi32")] extern "system" {
    fn CreateSolidBrush(color: u32) -> Hgdobj;
    fn DeleteObject(object: Hgdobj) -> i32;
    fn SelectObject(hdc: Hdc, object: Hgdobj) -> Hgdobj;
    fn Ellipse(hdc: Hdc, left: i32, top: i32, right: i32, bottom: i32) -> i32;
    fn RoundRect(hdc: Hdc, l: i32, t: i32, r: i32, b: i32, ew: i32, eh: i32) -> i32;
    fn CreatePen(style: i32, width: i32, color: u32) -> Hgdobj;
    fn CreateCompatibleDC(hdc: Hdc) -> Hdc;
    fn CreateCompatibleBitmap(hdc: Hdc, width: i32, height: i32) -> Hgdobj;
    fn DeleteDC(hdc: Hdc) -> i32;
    fn BitBlt(dest: Hdc, x: i32, y: i32, w: i32, h: i32, source: Hdc, sx: i32, sy: i32, rop: u32) -> i32;
}
#[link(name = "comdlg32")] extern "system" { fn GetOpenFileNameW(dialog: *mut OpenFileName) -> i32; }
#[link(name = "gdiplus")] extern "system" {
    fn GdiplusStartup(token: *mut usize, input: *const GdiplusInput, output: *mut c_void) -> u32;
    fn GdiplusShutdown(token: usize);
    fn GdipLoadImageFromFile(path: *const u16, image: *mut *mut c_void) -> u32;
    fn GdipDisposeImage(image: *mut c_void) -> u32;
    fn GdipCreateFromHDC(hdc: Hdc, graphics: *mut *mut c_void) -> u32;
    fn GdipDrawImageRectI(graphics: *mut c_void, image: *mut c_void, x: i32, y: i32, w: i32, h: i32) -> u32;
    fn GdipDeleteGraphics(graphics: *mut c_void) -> u32;
}

static mut MAIN: Hwnd = 0;
static mut LOCK: Hwnd = 0;
static mut RECORD: Hwnd = 0;
static mut WALLPAPER_LABEL: Hwnd = 0;
static mut RULE_LABEL: Hwnd = 0;
static mut IMAGE: *mut c_void = null_mut();
static mut GDIPLUS: usize = 0;
static mut DYNAMIC: bool = true;
static mut TICK: i32 = 0;
static mut RULE_X: [i32; MAX_STEPS] = [0; MAX_STEPS];
static mut RULE_Y: [i32; MAX_STEPS] = [0; MAX_STEPS];
static mut RULE_LEN: usize = 0;
static mut REC_X: [i32; MAX_STEPS] = [0; MAX_STEPS];
static mut REC_Y: [i32; MAX_STEPS] = [0; MAX_STEPS];
static mut REC_LEN: usize = 0;
static mut REC_STATE: i32 = 1;
static mut VERIFY_STEP: usize = 0;
static mut LOCK_STEP: usize = 0;
static mut STATUS: [u16; 128] = [0; 128];
static mut STATUS_LEN: usize = 0;

fn wide(text: &str) -> Vec<u16> { text.encode_utf16().chain(Some(0)).collect() }
const fn rgb(r: u32, g: u32, b: u32) -> u32 { r | (g << 8) | (b << 16) }
const COL_BG_TOP: u32 = rgb(178, 216, 245);
const COL_BG_BOTTOM: u32 = rgb(255, 250, 240);
const COL_CARD: u32 = rgb(255, 253, 248);
const COL_CARD_HI: u32 = rgb(255, 255, 252);
const COL_SHADOW: u32 = rgb(214, 222, 235);
const COL_ACCENT: u32 = rgb(255, 138, 101);
const COL_ACCENT_DARK: u32 = rgb(240, 118, 82);
const COL_ACCENT_LIGHT: u32 = rgb(255, 158, 124);
const COL_MINT: u32 = rgb(129, 199, 165);
const COL_SUN: u32 = rgb(255, 214, 122);
const COL_SUN_GLOW: u32 = rgb(255, 236, 179);
const COL_CLOUD: u32 = rgb(255, 255, 255);
const COL_EDGE: u32 = rgb(214, 235, 250);
const COL_TEXT_TITLE: u32 = rgb(52, 73, 102);
const COL_TEXT_BODY: u32 = rgb(110, 125, 145);
const COL_TEXT_ON_ACCENT: u32 = rgb(255, 251, 244);
const COL_DOT_OFF: u32 = rgb(213, 220, 230);
const COL_FACE_RING: u32 = rgb(255, 224, 178);
const COL_FACE: u32 = rgb(255, 251, 242);
const COL_BLUSH: u32 = rgb(255, 179, 156);
const COL_EYE: u32 = rgb(52, 73, 102);
const COL_PUPIL: u32 = rgb(35, 50, 72);
unsafe fn set_status(text: &str) { STATUS_LEN = 0; for (i, unit) in text.encode_utf16().take(127).enumerate() { STATUS[i] = unit; STATUS_LEN = i + 1; } }
unsafe fn status_text() -> String { String::from_utf16_lossy(&STATUS[..STATUS_LEN]) }
unsafe fn set_text(hwnd: Hwnd, value: &str) { let value = wide(value); SetWindowTextW(hwnd, value.as_ptr()); }
unsafe fn message(hwnd: Hwnd, text: &str, kind: u32) { let text = wide(text); let title = wide("云朵锁屏"); MessageBoxW(hwnd, text.as_ptr(), title.as_ptr(), kind); }
unsafe fn control(class: &str, text: &str, style: u32, x: i32, y: i32, w: i32, h: i32, parent: Hwnd, id: isize) -> Hwnd { let c = wide(class); let t = wide(text); CreateWindowExW(0, c.as_ptr(), t.as_ptr(), WS_CHILD | WS_VISIBLE | style, x, y, w, h, parent, id, GetModuleHandleW(null()), null_mut()) }
unsafe fn fill(hdc: Hdc, rect: &Rect, color: u32) { let brush = CreateSolidBrush(color); FillRect(hdc, rect, brush); DeleteObject(brush); }
unsafe fn oval(hdc: Hdc, l: i32, t: i32, r: i32, b: i32, color: u32) { let brush = CreateSolidBrush(color); let pen = CreatePen(0, 1, color); let old_brush = SelectObject(hdc, brush); let old_pen = SelectObject(hdc, pen); Ellipse(hdc, l, t, r, b); SelectObject(hdc, old_brush); SelectObject(hdc, old_pen); DeleteObject(brush); DeleteObject(pen); }
unsafe fn rounded(hdc: Hdc, rect: &Rect, radius: i32, color: u32) { let brush = CreateSolidBrush(color); let pen = CreatePen(0, 1, color); let old_brush = SelectObject(hdc, brush); let old_pen = SelectObject(hdc, pen); RoundRect(hdc, rect.left, rect.top, rect.right, rect.bottom, radius, radius); SelectObject(hdc, old_brush); SelectObject(hdc, old_pen); DeleteObject(brush); DeleteObject(pen); }
unsafe fn vgradient(hdc: Hdc, rect: &Rect, top: u32, bottom: u32) {
    let bands: i32 = 48; let h = rect.bottom - rect.top;
    let ch = |c: u32, s: u32| ((c >> s) & 0xff) as i32;
    for i in 0..bands {
        let mix = |a: i32, b: i32| (a + (b - a) * i / (bands - 1)) as u32;
        let color = rgb(mix(ch(top, 0), ch(bottom, 0)), mix(ch(top, 8), ch(bottom, 8)), mix(ch(top, 16), ch(bottom, 16)));
        let band = Rect { left: rect.left, top: rect.top + h * i / bands, right: rect.right, bottom: rect.top + h * (i + 1) / bands };
        fill(hdc, &band, color);
    }
}
unsafe fn label(hdc: Hdc, rect: Rect, text: &str, color: u32, flags: u32) { let text = wide(text); let mut rect = rect; SetTextColor(hdc, color); SetBkMode(hdc, TRANSPARENT); DrawTextW(hdc, text.as_ptr(), -1, &mut rect, flags); }
unsafe fn normalized(x: i32, y: i32, width: i32, height: i32) -> (i32, i32) { (x * 1000 / width.max(1), y * 1000 / height.max(1)) }
unsafe fn same_point(x: i32, y: i32, expected_x: i32, expected_y: i32) -> bool { (x - expected_x).abs() <= 55 && (y - expected_y).abs() <= 55 }

unsafe fn choose_static_wallpaper() {
    let mut file = [0u16; 520];
    let filter: Vec<u16> = "图片文件\0*.png;*.jpg;*.jpeg;*.bmp\0所有文件\0*.*\0\0".encode_utf16().collect();
    let title = wide("选择静态壁纸");
    let mut dialog = OpenFileName { size: std::mem::size_of::<OpenFileName>() as u32, owner: MAIN, instance: 0, filter: filter.as_ptr(), custom_filter: null_mut(), max_custom_filter: 0, filter_index: 1, file: file.as_mut_ptr(), max_file: file.len() as u32, file_title: null_mut(), max_file_title: 0, initial_dir: null(), title: title.as_ptr(), flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST, file_offset: 0, file_extension: 0, def_ext: null(), custom_data: 0, hook: null_mut(), template_name: null(), reserved: null_mut(), reserved_dword: 0, flags_ex: 0 };
    if GetOpenFileNameW(&mut dialog) == 0 { return; }
    if !IMAGE.is_null() { GdipDisposeImage(IMAGE); IMAGE = null_mut(); }
    if GdipLoadImageFromFile(file.as_ptr(), &mut IMAGE) == 0 {
        DYNAMIC = false;
        let path = String::from_utf16_lossy(&file[..file.iter().position(|&c| c == 0).unwrap_or(0)]);
        let name = path.rsplit(['\\', '/']).next().unwrap_or("自定义图片");
        let _ = name; InvalidateRect(MAIN, null(), 0);
    } else { DYNAMIC = true; message(MAIN, "图片读取失败，已帮你切换回动态云朵天空。", MB_ICONERROR); }
}
unsafe fn use_dynamic_wallpaper() { DYNAMIC = true; InvalidateRect(MAIN, null(), 0); }
unsafe fn create_recording() {
    REC_LEN = 0; REC_STATE = 1; VERIFY_STEP = 0; TICK = 0; set_status("第一遍：随心依次点击你想设置的任意位置，然后点击“完成第一遍”就好。");
    let cls = wide("PlayLockRecord"); let title = wide("云朵锁屏 · 录制解锁动作"); let w = GetSystemMetrics(SM_CXSCREEN); let h = GetSystemMetrics(SM_CYSCREEN);
    ShowWindow(MAIN, SW_HIDE); RECORD = CreateWindowExW(8, cls.as_ptr(), title.as_ptr(), WS_POPUP | WS_VISIBLE, 0, 0, w, h, 0, 0, GetModuleHandleW(null()), null_mut());
}
unsafe fn begin_lock() {
    if RULE_LEN < 2 { message(MAIN, "请先录制并确认至少两步解锁动作。", MB_ICONERROR); return; }
    LOCK_STEP = 0; TICK = 0; set_status("按你录制的顺序轻点画面吧。每对一步，就会点亮一颗小星星。 ");
    let cls = wide("PlayLockLock"); let title = wide("云朵锁屏 · 互动锁屏"); let w = GetSystemMetrics(SM_CXSCREEN); let h = GetSystemMetrics(SM_CYSCREEN);
    ShowWindow(MAIN, SW_HIDE); LOCK = CreateWindowExW(8, cls.as_ptr(), title.as_ptr(), WS_POPUP | WS_VISIBLE, 0, 0, w, h, 0, 0, GetModuleHandleW(null()), null_mut());
}
unsafe fn complete_lock() { if LOCK != 0 { KillTimer(LOCK, 1); KillTimer(LOCK, 2); DestroyWindow(LOCK); LOCK = 0; } ShowWindow(MAIN, SW_SHOW); message(MAIN, "互动锁屏已解除。系统登录安全设置没有被修改。", MB_ICONINFORMATION); }
unsafe fn complete_recording() {
    RULE_LEN = REC_LEN; for i in 0..RULE_LEN { RULE_X[i] = REC_X[i]; RULE_Y[i] = REC_Y[i]; }
    InvalidateRect(MAIN, null(), 0);
    if RECORD != 0 { KillTimer(RECORD, 1); DestroyWindow(RECORD); RECORD = 0; }
    ShowWindow(MAIN, SW_SHOW); message(MAIN, "解锁动作已保存。现在可以开启互动锁屏。", MB_ICONINFORMATION);
}

unsafe fn stamp_button(hdc: Hdc, rect: Rect, text: &str, red: bool) {
    let shadow = Rect { left: rect.left + 3, top: rect.top + 4, right: rect.right + 3, bottom: rect.bottom + 4 };
    rounded(hdc, &shadow, 18, COL_SHADOW);
    rounded(hdc, &rect, 18, if red { COL_ACCENT } else { COL_CARD });
    let inset = Rect { left: rect.left + 4, top: rect.top + 4, right: rect.right - 4, bottom: rect.bottom - 4 };
    rounded(hdc, &inset, 14, if red { COL_ACCENT_LIGHT } else { COL_CARD_HI });
    label(hdc, inset, text, if red { COL_TEXT_ON_ACCENT } else { COL_TEXT_TITLE }, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
}
unsafe fn draw_background(hdc: Hdc, width: i32, height: i32) {
    if !DYNAMIC && !IMAGE.is_null() {
        let mut graphics: *mut c_void = null_mut();
        if GdipCreateFromHDC(hdc, &mut graphics) == 0 { GdipDrawImageRectI(graphics, IMAGE, 0, 0, width, height); GdipDeleteGraphics(graphics); }
    } else {
        let all = Rect { left: 0, top: 0, right: width, bottom: height }; vgradient(hdc, &all, COL_BG_TOP, COL_BG_BOTTOM);
        for i in 0..96 { let x = ((i * 71 + TICK * (1 + i % 2) / 2) % (width + 20)) - 10; let y = ((i * 113 + TICK / 3) % (height + 20)) - 10; let s = 2 + i % 4; oval(hdc, x, y, x + s, y + s, match i % 3 { 0 => COL_CLOUD, 1 => COL_SUN, _ => COL_MINT }); }
        let sx = width - 150 + (TICK % 24) - 12; oval(hdc, sx - 96, 40, sx + 96, 232, COL_SUN_GLOW); oval(hdc, sx - 82, 54, sx + 82, 218, COL_SUN);
        for c in 0..3 { let drift = (TICK / 4 + c * 240) % (width + 260) - 130; let cy = height - 120 + c * 34; oval(hdc, drift - 66, cy, drift + 6, cy + 44, COL_CLOUD); oval(hdc, drift - 24, cy - 22, drift + 58, cy + 40, COL_CLOUD); oval(hdc, drift + 26, cy + 2, drift + 96, cy + 44, COL_CLOUD); oval(hdc, drift - 44, cy + 14, drift + 78, cy + 52, COL_CLOUD); }
    }
    let left = Rect { left: 18, top: 18, right: 26, bottom: height - 18 }; let right = Rect { left: width - 26, top: 18, right: width - 18, bottom: height - 18 }; fill(hdc, &left, COL_EDGE); fill(hdc, &right, COL_EDGE);
}
unsafe fn draw_guardian(hdc: Hdc, width: i32, height: i32, title: &str, subtitle: &str, progress: usize, total: usize) {
    let cx = width / 2; let cy = height / 2 - 36;
    let shadow = Rect { left: cx - 315, top: cy - 286, right: cx + 315, bottom: cy + 289 }; let panel = Rect { left: cx - 320, top: cy - 292, right: cx + 310, bottom: cy + 281 }; rounded(hdc, &shadow, 42, COL_SHADOW); rounded(hdc, &panel, 42, COL_CARD);
    let stamp = Rect { left: panel.left + 24, top: panel.top + 22, right: panel.left + 88, bottom: panel.top + 82 }; rounded(hdc, &stamp, 20, COL_MINT); label(hdc, stamp, "锁", COL_TEXT_ON_ACCENT, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
    label(hdc, Rect { left: panel.left + 105, top: panel.top + 22, right: panel.right - 25, bottom: panel.top + 55 }, title, COL_TEXT_TITLE, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
    label(hdc, Rect { left: panel.left + 45, top: panel.top + 68, right: panel.right - 45, bottom: panel.top + 99 }, subtitle, COL_TEXT_BODY, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
    oval(hdc, cx - 190, cy - 132, cx + 190, cy + 171, COL_FACE_RING); oval(hdc, cx - 168, cy - 110, cx + 168, cy + 160, COL_FACE);
    oval(hdc, cx - 128, cy - 27, cx - 30, cy + 35, rgb(255, 253, 246)); oval(hdc, cx + 30, cy - 27, cx + 128, cy + 35, rgb(255, 253, 246));
    oval(hdc, cx - 146, cy + 48, cx - 96, cy + 78, COL_BLUSH); oval(hdc, cx + 96, cy + 48, cx + 146, cy + 78, COL_BLUSH);
    let blink = if DYNAMIC && TICK % 50 > 46 { 9 } else { 0 }; oval(hdc, cx - 99, cy - 10 + blink, cx - 58, cy + 23 - blink, COL_EYE); oval(hdc, cx + 58, cy - 10 + blink, cx + 99, cy + 23 - blink, COL_EYE); oval(hdc, cx - 84, cy + 1 + blink, cx - 69, cy + 18 - blink, COL_PUPIL); oval(hdc, cx + 69, cy + 1 + blink, cx + 84, cy + 18 - blink, COL_PUPIL);
    oval(hdc, cx - 34, cy + 76, cx + 34, cy + 122, COL_ACCENT_DARK); oval(hdc, cx - 34, cy + 62, cx + 34, cy + 106, COL_FACE);
    let dots = total.min(MAX_STEPS); for i in 0..dots { let x = cx - (dots as i32 * 16) + i as i32 * 32; oval(hdc, x, cy + 190, x + 18, cy + 208, if i < progress { COL_ACCENT } else { COL_DOT_OFF }); }
    label(hdc, Rect { left: panel.left + 38, top: cy + 228, right: panel.right - 38, bottom: cy + 262 }, &status_text(), COL_TEXT_BODY, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
}
unsafe fn draw_record_markers(hdc: Hdc, width: i32, height: i32) { for i in 0..REC_LEN { let x = REC_X[i] * width / 1000; let y = REC_Y[i] * height / 1000; oval(hdc, x - 13, y - 13, x + 13, y + 13, COL_ACCENT); label(hdc, Rect { left: x - 9, top: y - 8, right: x + 9, bottom: y + 9 }, &(i + 1).to_string(), COL_TEXT_ON_ACCENT, DT_CENTER | DT_SINGLELINE | DT_VCENTER); } }
unsafe fn draw_setup(hdc: Hdc, width: i32, height: i32) {
    label(hdc, Rect { left: 44, top: 38, right: width - 44, bottom: 80 }, "云朵锁屏", COL_TEXT_TITLE, DT_CENTER | DT_SINGLELINE | DT_VCENTER); label(hdc, Rect { left: 44, top: 80, right: width - 44, bottom: 108 }, "把解锁变成一段云上小游戏", COL_TEXT_BODY, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
    let card = Rect { left: 48, top: 135, right: width - 48, bottom: height - 82 }; rounded(hdc, &card, 26, COL_CARD);
    label(hdc, Rect { left: 75, top: 158, right: width - 75, bottom: 184 }, "壁纸风格", COL_TEXT_TITLE, DT_CENTER | DT_SINGLELINE | DT_VCENTER); stamp_button(hdc, Rect { left: 76, top: 201, right: width / 2 - 9, bottom: 253 }, "选择静态图片", !DYNAMIC); stamp_button(hdc, Rect { left: width / 2 + 9, top: 201, right: width - 76, bottom: 253 }, "动态云朵天空", DYNAMIC);
    label(hdc, Rect { left: 72, top: 266, right: width - 72, bottom: 290 }, if DYNAMIC { "当前使用：动态云朵天空" } else { "当前使用：自选静态图片" }, COL_TEXT_BODY, DT_CENTER | DT_SINGLELINE | DT_VCENTER); label(hdc, Rect { left: 75, top: 310, right: width - 75, bottom: 337 }, "解锁小游戏", COL_TEXT_TITLE, DT_CENTER | DT_SINGLELINE | DT_VCENTER); stamp_button(hdc, Rect { left: 76, top: 352, right: width - 76, bottom: 406 }, "录制 / 修改解锁动作", false);
    let rule = if RULE_LEN < 2 { "还没有录制规则 · 先完成两遍点击确认吧".to_string() } else { format!("已保存 {} 步规则 · 已完成二次确认", RULE_LEN) }; label(hdc, Rect { left: 70, top: 417, right: width - 70, bottom: 444 }, &rule, COL_TEXT_BODY, DT_CENTER | DT_SINGLELINE | DT_VCENTER); stamp_button(hdc, Rect { left: 150, top: 469, right: width - 150, bottom: 526 }, "开启互动锁屏", true);
    label(hdc, Rect { left: 66, top: height - 64, right: width - 66, bottom: height - 40 }, "第一遍自由布置 · 第二遍确认 · 每一下点击都由你定义", COL_TEXT_BODY, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
}
unsafe fn render(hdc: Hdc, width: i32, height: i32, mode: i32) {
    draw_background(hdc, width, height);
    if mode == 0 { draw_setup(hdc, width, height); return; }
    if mode == 1 { draw_guardian(hdc, width, height, "云朵守门人 · 互动锁屏", "按你的小游戏顺序点击，叫醒守护者吧", LOCK_STEP, RULE_LEN); }
    else { let heading = if REC_STATE == 1 { "云朵守门人 · 录制第一遍" } else { "云朵守门人 · 确认第二遍" }; let sub = if REC_STATE == 1 { "在画面任意位置，轻松点出你的专属顺序" } else { "再完整重复一遍刚才的位置与顺序就好" }; draw_guardian(hdc, width, height, heading, sub, if REC_STATE == 1 { REC_LEN } else { VERIFY_STEP }, REC_LEN); draw_record_markers(hdc, width, height); let y = height - 100; stamp_button(hdc, Rect { left: width / 2 - 170, top: y, right: width / 2 - 12, bottom: y + 45 }, if REC_STATE == 1 { "完成第一遍" } else { "请按规则确认" }, true); stamp_button(hdc, Rect { left: width / 2 + 12, top: y, right: width / 2 + 170, bottom: y + 45 }, "重新录制", false); }
    label(hdc, Rect { left: 36, top: height - 38, right: width - 36, bottom: height - 12 }, "这是登录后的互动覆盖层，不会替代或绕过系统登录验证，请安心玩。", COL_TEXT_BODY, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
}
unsafe fn double_buffer_paint(hwnd: Hwnd, mode: i32) {
    let mut ps: PaintStruct = std::mem::zeroed(); let screen = BeginPaint(hwnd, &mut ps); let mut rect = Rect { left: 0, top: 0, right: 0, bottom: 0 }; GetClientRect(hwnd, &mut rect); let width = rect.right - rect.left; let height = rect.bottom - rect.top; let memory = CreateCompatibleDC(screen); let bitmap = CreateCompatibleBitmap(screen, width, height); let old = SelectObject(memory, bitmap); render(memory, width, height, mode); BitBlt(screen, 0, 0, width, height, memory, 0, 0, SRCCOPY); SelectObject(memory, old); DeleteObject(bitmap); DeleteDC(memory); EndPaint(hwnd, &ps);
}
unsafe fn raw_click(lp: Lparam) -> (i32, i32) { ((lp as i32 & 0xffff) as i16 as i32, ((lp as i32 >> 16) & 0xffff) as i16 as i32) }
unsafe fn screen_click(lp: Lparam) -> (i32, i32) { let (x, y) = raw_click(lp); normalized(x, y, GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) }
unsafe extern "system" fn main_proc(hwnd: Hwnd, msg: u32, wp: Wparam, lp: Lparam) -> Lresult {
    match msg {
        WM_CREATE => { SetTimer(hwnd, 3, 55, null()); 0 }
        WM_TIMER if wp == 3 => { if DYNAMIC { TICK = TICK.wrapping_add(1); InvalidateRect(hwnd, null(), 0); } 0 }
        WM_PAINT => { double_buffer_paint(hwnd, 0); 0 }
        WM_LBUTTONDOWN => {
            let (x, y) = raw_click(lp); let mut client = Rect { left: 0, top: 0, right: 0, bottom: 0 }; GetClientRect(hwnd, &mut client); let w = client.right;
            if y >= 201 && y <= 253 { if x < w / 2 { choose_static_wallpaper(); } else { use_dynamic_wallpaper(); } }
            else if y >= 352 && y <= 406 { create_recording(); }
            else if y >= 469 && y <= 526 { begin_lock(); }
            0
        }
        WM_DESTROY => { KillTimer(hwnd, 3); if !IMAGE.is_null() { GdipDisposeImage(IMAGE); IMAGE = null_mut(); } PostQuitMessage(0); 0 }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
unsafe extern "system" fn record_proc(hwnd: Hwnd, msg: u32, wp: Wparam, lp: Lparam) -> Lresult {
    match msg {
        WM_CREATE => { if DYNAMIC { SetTimer(hwnd, 1, 32, null()); } 0 }
        WM_TIMER if wp == 1 => { TICK = TICK.wrapping_add(1); InvalidateRect(hwnd, null(), 0); 0 }
        WM_TIMER if wp == 2 => { complete_recording(); 0 }
        WM_PAINT => { double_buffer_paint(hwnd, 2); 0 }
        WM_LBUTTONDOWN => {
            let (raw_x, raw_y) = raw_click(lp); let w = GetSystemMetrics(SM_CXSCREEN); let h = GetSystemMetrics(SM_CYSCREEN); let y = h - 100;
            if raw_y >= y && raw_y <= y + 48 && raw_x >= w / 2 - 170 && raw_x <= w / 2 - 12 {
                if REC_STATE == 1 { if REC_LEN < 2 { message(hwnd, "再多点一下吧～至少需要录制两步点击动作。", MB_ICONERROR); } else { REC_STATE = 2; VERIFY_STEP = 0; set_status("第二遍：按完全相同的顺序再点一次刚才的位置就好。 "); InvalidateRect(hwnd, null(), 0); } }
                return 0;
            }
            if raw_y >= y && raw_y <= y + 48 && raw_x >= w / 2 + 12 && raw_x <= w / 2 + 170 { REC_STATE = 1; REC_LEN = 0; VERIFY_STEP = 0; set_status("已清空啦，轻松重新录制第一遍点击动作吧。 "); InvalidateRect(hwnd, null(), 0); return 0; }
            let (x, y) = screen_click(lp);
            if REC_STATE == 1 { if REC_LEN < MAX_STEPS { REC_X[REC_LEN] = x; REC_Y[REC_LEN] = y; REC_LEN += 1; set_status(&format!("第一遍已录制 {} 步啦；可以继续点击，或选择“完成第一遍”。", REC_LEN)); } else { set_status("最多支持 12 步哦，选择“完成第一遍”去确认吧。 "); } }
            else if same_point(x, y, REC_X[VERIFY_STEP], REC_Y[VERIFY_STEP]) { VERIFY_STEP += 1; if VERIFY_STEP == REC_LEN { set_status("确认成功！正在保存你的解锁小游戏…"); InvalidateRect(hwnd, null(), 0); SetTimer(hwnd, 2, 650, null()); } else { set_status(&format!("确认正确：{}/{} 步，继续加油！", VERIFY_STEP, REC_LEN)); } }
            else { VERIFY_STEP = 0; set_status("位置或顺序不一致，没关系，确认已从第一步重新开始。 "); }
            InvalidateRect(hwnd, null(), 0); 0
        }
        WM_DESTROY => { RECORD = 0; ShowWindow(MAIN, SW_SHOW); 0 }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
unsafe extern "system" fn lock_proc(hwnd: Hwnd, msg: u32, wp: Wparam, lp: Lparam) -> Lresult {
    match msg {
        WM_CREATE => { if DYNAMIC { SetTimer(hwnd, 1, 32, null()); } 0 }
        WM_TIMER if wp == 1 => { TICK = TICK.wrapping_add(1); InvalidateRect(hwnd, null(), 0); 0 }
        WM_TIMER if wp == 2 => { complete_lock(); 0 }
        WM_PAINT => { double_buffer_paint(hwnd, 1); 0 }
        WM_LBUTTONDOWN => { let (x, y) = screen_click(lp); if same_point(x, y, RULE_X[LOCK_STEP], RULE_Y[LOCK_STEP]) { LOCK_STEP += 1; if LOCK_STEP == RULE_LEN { set_status("规则正确！守护者正在开心地让路…"); SetTimer(hwnd, 2, 650, null()); } else { set_status(&format!("正确！已完成 {}/{} 步，继续吧。", LOCK_STEP, RULE_LEN)); } } else { LOCK_STEP = 0; set_status("顺序或位置不对，别紧张，从第一步重新开始就好。 "); } InvalidateRect(hwnd, null(), 0); 0 }
        WM_DESTROY => { LOCK = 0; ShowWindow(MAIN, SW_SHOW); 0 }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
unsafe fn register(name: &str, proc: unsafe extern "system" fn(Hwnd, u32, Wparam, Lparam) -> Lresult) { let name = wide(name); let wc = WndClass { style: 0, proc: Some(proc), cls_extra: 0, wnd_extra: 0, instance: GetModuleHandleW(null()), icon: 0, cursor: 0, background: 6, menu_name: null(), class_name: name.as_ptr() }; RegisterClassW(&wc); }
fn main() { unsafe {
    let input = GdiplusInput { version: 1, callback: null_mut(), suppress_background_thread: 0, suppress_external_codecs: 0 }; GdiplusStartup(&mut GDIPLUS, &input, null_mut());
    register("PlayLockMain", main_proc); register("PlayLockRecord", record_proc); register("PlayLockLock", lock_proc);
    let class = wide("PlayLockMain"); let title = wide("云朵锁屏"); MAIN = CreateWindowExW(0, class.as_ptr(), title.as_ptr(), WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_VISIBLE, 0, 0, 620, 640, 0, 0, GetModuleHandleW(null()), null_mut()); ShowWindow(MAIN, SW_SHOW); UpdateWindow(MAIN);
    let mut msg: Msg = std::mem::zeroed(); while GetMessageW(&mut msg, 0, 0, 0) > 0 { TranslateMessage(&msg); DispatchMessageW(&msg); } GdiplusShutdown(GDIPLUS);
} }




