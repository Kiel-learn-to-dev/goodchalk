//! Cửa sổ, bút, nút bấm và phần tự đo.
use crate::{go_chu::{Ask, Entry}, gpu::*, tai::{Job, Loader}};
use bangphan::{tay::Tay, bpt, de, dung, mopdf, pdf, tex, geo::*, sound::Cmd, store::*, *};
use std::path::{Path, PathBuf};
use std::cell::RefCell;
use std::fmt::Write as _;
use windows::core::{w, Result, HSTRING, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows::Win32::System::ProcessStatus::*;
use windows::Win32::System::Threading::{GetCurrentProcess, GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL};
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::*;
use windows::Win32::UI::Controls::Dialogs::*;
use windows::Win32::UI::Controls::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Input::Pointer::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[path = "lab_ui.rs"] mod lab_ui;
#[path = "ly_ui.rs"] mod ly_ui;
#[path = "to_ui.rs"] mod to_ui; #[path = "chon.rs"] mod chon;
#[path = "oxyz_ui.rs"] mod oxyz_ui;
#[path = "oxy_ui.rs"] mod oxy_ui;
#[path = "bieudo_ui.rs"] mod bieudo_ui;
#[path = "chidan.rs"] mod chidan;

#[derive(Clone, Copy)]
struct In { x: f32, y: f32, p: f32, t: i64, pen: bool, pressure: bool, erase: bool }
enum Ev { Down(In), Move(In), Up, Hover(f32, f32), MidDown(f32, f32), MidMove(f32, f32), MidUp, Wheel(f32, bool, f32, f32), Key(u16, bool), Char(char, u32), Loaded, Size, Paint, Drop(Vec<std::path::PathBuf>) }
// Con trỏ đang dùng trên bảng, và vùng giao diện (cao thanh trên, rộng cột trang, đáy) nơi hiện mũi tên thường.
thread_local! { static CUR: std::cell::Cell<(HCURSOR, i32, i32, i32)> = const { std::cell::Cell::new((HCURSOR(std::ptr::null_mut()), 0, 0, 0)) }; }
thread_local! { static EV: RefCell<Vec<Ev>> = const { RefCell::new(Vec::new()) }; }
fn post(e: Ev) { EV.with(|q| q.borrow_mut().push(e)); }

pub fn fatal(m: &str) { unsafe { MessageBoxW(None, &HSTRING::from(format!("Bảng phấn gặp lỗi:\n{m}")), w!("Bảng phấn"), MB_ICONERROR); } }
fn qpc() -> i64 { let mut v = 0; unsafe { let _ = QueryPerformanceCounter(&mut v); } v }
fn lo(l: LPARAM) -> f32 { (l.0 & 0xffff) as i16 as f32 }
fn hi(l: LPARAM) -> f32 { ((l.0 >> 16) & 0xffff) as i16 as f32 }

/// Số lần tọa độ mịn lệch với tọa độ Windows báo. Lệch vài lần thì thôi dùng, nếu không điểm mịn điểm thô xen nhau làm nét giật bậc.
static LECH: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
unsafe fn pen_in(h: HWND, i: &POINTER_PEN_INFO) -> In {
    let pi = &i.pointerInfo;
    let mut pt = pi.ptPixelLocation; let (sx, sy) = (pt.x as f32, pt.y as f32);
    let _ = ScreenToClient(h, &mut pt);
    let (mut x, mut y) = (pt.x as f32, pt.y as f32);
    // tọa độ mịn hơn một điểm ảnh, chỉ dùng khi bảng vẽ chia nhỏ hơn điểm ảnh thật và khớp với tọa độ Windows báo; bảng chia thô mà dùng thì nét giật bậc
    let (mut dr, mut sr) = (RECT::default(), RECT::default());
    if GetPointerDeviceRects(pi.sourceDevice, &mut dr, &mut sr).is_ok() && dr.right - dr.left >= 2 * (sr.right - sr.left) && dr.bottom - dr.top >= 2 * (sr.bottom - sr.top) && sr.right > sr.left {
        let fx = sr.left as f32 + (pi.ptHimetricLocation.x - dr.left) as f32 * (sr.right - sr.left) as f32 / (dr.right - dr.left) as f32;
        let fy = sr.top as f32 + (pi.ptHimetricLocation.y - dr.top) as f32 * (sr.bottom - sr.top) as f32 / (dr.bottom - dr.top) as f32;
        if LECH.load(std::sync::atomic::Ordering::Relaxed) < 3 { if (fx - sx).abs() < 1.6 && (fy - sy).abs() < 1.6 { x += fx - sx; y += fy - sy; } else { LECH.fetch_add(1, std::sync::atomic::Ordering::Relaxed); } }
    }
    let has = i.penMask & PEN_MASK_PRESSURE != 0;
    let t = if pi.PerformanceCount != 0 { pi.PerformanceCount as i64 } else { qpc() };
    In { x, y, p: if has { i.pressure as f32 / 1024.0 } else { 0.5 }, t, pen: true, pressure: has, erase: i.penFlags & (PEN_FLAG_BARREL | PEN_FLAG_INVERTED | PEN_FLAG_ERASER) != 0 }
}
unsafe fn mouse_in(l: LPARAM, erase: bool) -> In { In { x: lo(l), y: hi(l), p: 0.5, t: qpc(), pen: false, pressure: false, erase } }

// Điểm chuột đã xử lý gần nhất, tính theo màn hình.
thread_local! { static CHUOT: std::cell::Cell<(i32, i32, u32)> = const { std::cell::Cell::new((0, 0, 0)) }; }
fn diem_man() -> (i32, i32, u32) { unsafe { let p = GetMessagePos(); (p as i16 as i32, (p >> 16) as i16 as i32, GetMessageTime() as u32) } }
/// Bảng vẽ chạy ở chế độ chuột: Windows gộp các lần di chuyển trong lúc app đang vẽ khung.
/// Lấy lại những điểm bị gộp để nét cong không thành gãy khúc. Có gì không khớp thì chỉ dùng điểm cuối.
unsafe fn chuot_giua(h: HWND, l: LPARAM, erase: bool) -> Vec<In> {
    let cuoi = mouse_in(l, erase); let truoc = CHUOT.with(|c| c.get()); let nay = diem_man(); CHUOT.with(|c| c.set(nay));
    let hoi = MOUSEMOVEPOINT { x: nay.0 & 0xffff, y: nay.1 & 0xffff, time: nay.2, dwExtraInfo: 0 }; let mut b = [MOUSEMOVEPOINT::default(); 64];
    let n = GetMouseMovePointsEx(std::mem::size_of::<MOUSEMOVEPOINT>() as u32, &hoi, &mut b, GMMP_USE_DISPLAY_POINTS); if n < 2 { return vec![cuoi]; }
    let am = |v: i32| if v > 32767 { v - 65536 } else { v }; let v: Vec<(i32, i32, u32)> = b[..(n as usize).min(64)].iter().map(|q| (am(q.x), am(q.y), q.time)).collect();
    let mut fr = 0; let _ = QueryPerformanceFrequency(&mut fr);
    bangphan::giua_hai_diem(truoc, nay, &v).into_iter().map(|q| { let mut p = POINT { x: q.0, y: q.1 }; let _ = ScreenToClient(h, &mut p); In { x: p.x as f32, y: p.y as f32, t: cuoi.t - nay.2.wrapping_sub(q.2) as i64 * fr / 1000, ..mouse_in(l, erase) } }).chain([cuoi]).collect()
}

unsafe extern "system" fn wndproc(h: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    // chuột do Windows suy ra từ bút hoặc cảm ứng: bỏ qua
    if (WM_MOUSEFIRST..=WM_MOUSELAST).contains(&m) && m != WM_MOUSEWHEEL && (GetMessageExtraInfo().0 as u32 & 0xFFFFFF00) == 0xFF515700 { return LRESULT(0); }
    match m {
        WM_POINTERDOWN | WM_POINTERUPDATE | WM_POINTERUP => {
            let id = (wp.0 & 0xffff) as u32; let mut ty = POINTER_INPUT_TYPE::default();
            if GetPointerType(id, &mut ty).is_ok() && ty == PT_PEN {
                let mut one = POINTER_PEN_INFO::default();
                if GetPointerPenInfo(id, &mut one).is_ok() {
                    let mut n = one.pointerInfo.historyCount.clamp(1, 256);
                    let mut v = vec![POINTER_PEN_INFO::default(); n as usize];
                    if GetPointerPenInfoHistory(id, &mut n, Some(v.as_mut_ptr())).is_err() { v[0] = one; n = 1; }
                    match m {
                        WM_POINTERDOWN => post(Ev::Down(pen_in(h, &one))),
                        _ => { let on = |i: &POINTER_PEN_INFO| i.pointerInfo.pointerFlags.0 & POINTER_FLAG_INCONTACT.0 != 0; for i in v[..(n as usize).min(v.len())].iter().rev() { if on(i) { post(Ev::Move(pen_in(h, i))); } } if m == WM_POINTERUP { post(Ev::Up); } else if !on(&one) { let q = pen_in(h, &one); post(Ev::Hover(q.x, q.y)); } }
                    }
                    return LRESULT(0);
                }
            }
        }
        WM_POINTERCAPTURECHANGED => { post(Ev::Up); return LRESULT(0); }
        0x02CC => return LRESULT(0x0001_0019), // tắt nhấn giữ, gợn sóng và vuốt nhanh của bút
        WM_LBUTTONDOWN | WM_RBUTTONDOWN => { SetCapture(h); CHUOT.with(|c| c.set(diem_man())); post(Ev::Down(mouse_in(l, m == WM_RBUTTONDOWN))); return LRESULT(0); }
        WM_MBUTTONDOWN => { SetCapture(h); post(Ev::MidDown(lo(l), hi(l))); return LRESULT(0); }
        WM_MOUSEMOVE => {
            if wp.0 & 0x3 != 0 { for i in chuot_giua(h, l, wp.0 & 0x2 != 0) { post(Ev::Move(i)); } } else if wp.0 & 0x10 != 0 { post(Ev::MidMove(lo(l), hi(l))); } else { post(Ev::Hover(lo(l), hi(l))); }
            return LRESULT(0);
        }
        // nhấc bút nhanh thì đoạn cuối chưa kịp báo, lấy nốt rồi mới kết thúc nét
        WM_LBUTTONUP | WM_RBUTTONUP => { let _ = ReleaseCapture(); let (c, d) = (CHUOT.with(|c| c.get()), diem_man()); if (c.0, c.1) != (d.0, d.1) { for i in chuot_giua(h, l, m == WM_RBUTTONUP) { post(Ev::Move(i)); } } post(Ev::Up); return LRESULT(0); }
        WM_MBUTTONUP => { let _ = ReleaseCapture(); post(Ev::MidUp); return LRESULT(0); }
        WM_MOUSEWHEEL => { let mut p = POINT { x: lo(l) as i32, y: hi(l) as i32 }; let _ = ScreenToClient(h, &mut p); post(Ev::Wheel(((wp.0 >> 16) & 0xffff) as i16 as f32 / 120.0, wp.0 & 0x8 != 0, p.x as f32, p.y as f32)); return LRESULT(0); }
        WM_KEYDOWN => { post(Ev::Key(wp.0 as u16, GetKeyState(VK_CONTROL.0 as i32) < 0)); return LRESULT(0); }
        WM_CHAR => { if let Some(c) = char::from_u32(wp.0 as u32) { post(Ev::Char(c, GetMessageTime() as u32)); } return LRESULT(0); }
        crate::tai::MSG => { post(Ev::Loaded); return LRESULT(0); }
        WM_SIZE => { post(Ev::Size); return LRESULT(0); }
        WM_SETCURSOR if (l.0 & 0xffff) as u32 == HTCLIENT => {
            let (c, top, left, bottom) = CUR.with(|c| c.get()); let mut p = POINT::default(); let _ = GetCursorPos(&mut p); let _ = ScreenToClient(h, &mut p);
            let ui = c.is_invalid() || p.y < top || p.x < left || p.y > bottom; SetCursor(if ui { LoadCursorW(None, IDC_ARROW).ok() } else { Some(c) }); return LRESULT(1);
        }
        WM_DROPFILES => {
            let d = HDROP(wp.0 as _); let n = DragQueryFileW(d, u32::MAX, None); let mut v = vec![];
            for i in 0..n { let mut b = [0u16; 1024]; let k = DragQueryFileW(d, i, Some(&mut b)); v.push(PathBuf::from(String::from_utf16_lossy(&b[..k as usize]))); }
            DragFinish(d); post(Ev::Drop(v)); return LRESULT(0);
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => { let _ = ValidateRect(Some(h), None); post(Ev::Paint); return LRESULT(0); }
        WM_DESTROY => { PostQuitMessage(0); return LRESULT(0); }
        _ => {}
    }
    DefWindowProcW(h, m, wp, l)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Slot(u8), Pen, Kind(u8), Dash(u8), Color(u8), SizeBar, FadeBar, ThickBar, Dir, Tool(Tool), Undo, Redo, Fill, Bench, Clear, Hide, Side, Menu, Image,
    EraseSize(u8), CoTay, Chon(u8), SelDel, SelCopy, SelColor, Shape(T), Line(u8), Ruler, Protractor, Compass, Page(usize), AddPage, DelPage, New, Open, SaveAs, Tex, TexSample, TexSize(u8), TexBlank(u8), Rows(i32), Pdf(bool), Png, Folder, Recent(usize), Stats, Full, Sound, VolBar, Mute, CdBat, Voice(u8), Type(char), EntryEnd(bool), Paper, System, Corners, Edge, Neat(u8), Hold, Line2, Curtain, Mark, Timer(u8), Ham, Bien, Oxy, Mot, Letter(u8), Prime, Magnet, Face(u8), AutoName, Tip(u8), Truc(u8),
    Lab(u8), LabPick(u16), LabKieu(u8), LabVong, LabLong, LabGo(u8), LyLam(u8), LabNt(u8), LabCho(bool), KieuGo(bool), LabHuu(u8), Xyz(u8), XyzBai(u8), /// biểu đồ, lượng giác, tích phân (bieudo_ui.rs)
    HuongDan, Bd(u8), /// tô màu (to_ui.rs)
    To(u8),
}
pub struct Btn { pub r: [f32; 4], pub a: Act, pub label: String }
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Tool { Pen, Eraser, To, Select, Shape, Plot, Oxy, Solid, Oxyz, Stat, Lab, Ly, Gear, Space, Laser, Teach }
/// Mép dụng cụ mà nét đang bám theo.
#[derive(Clone, Copy)]
enum Edge { Line(P, P) }
enum Drag {
    None, Ink(Tay, Vec<Seg>, u8, Option<Edge>), Erase { off: Vec<u32>, on: Vec<u32>, whole: bool, at: P }, /// `item`: phần tô cũ đang sửa; `trong`: bấm ngay trên phần tô
    To { g: Geo, id: u32, item: u32, trong: bool, from: P, moved: bool }, Slider(Act), Pan(f32, f32),
    Lasso(Vec<P>), Cat(P, P), SelMove { from: P, now: P, scale: bool }, Turn { c: P, a0: f32, a: f32 }, Truc { g0: Geo, g: Geo, ax: u32, h: u8, from: P, dirty: Vec<bool>, moved: bool }, Che(f32), Mark(P, P), Space(f32, f32), Laser, Lab(P, P), /// hệ trục, chỗ bấm xuống, chỗ bút đang đứng: ngang là x và y, kéo dọc là z
    Xyz(u32, P, P),
    Shape { w0: P, now: P }, Geo { g0: Geo, g: Geo, id: u32, whole: bool, from: P, dirty: Vec<bool>, moved: bool, /// vết các điểm đang theo dõi, và điểm tự chạy
        trail: Vec<(u32, Vec<P>)>, run: Option<i64> },
    RulerMove(P, P), RulerTurn(f32), ProMove(P, P), ProTurn, NeedleMove(P, P), LegMove(f32), Arc { b: Builder, s: Vec<Seg>, last: f32, a: f32 }, Side(f32, f32),
}
struct Phase { name: &'static str, gaps: Vec<f32>, work: Vec<f32> }
struct Bench { step: usize, start: i64, res: Vec<Phase>, saved: Board, saved_view: View, pen: usize, last: i64 }

/// Thước dài 20 ô, cao 1,6 ô; tính bằng đơn vị bảng nên phóng to cùng bài.
const LEFT_LINE: f32 = 130.0;
const RULER: [f32; 2] = [1100.0, 88.0];
const PRO_R: f32 = 300.0;
struct Gear { ruler: Option<(P, f32)>, pro: Option<(P, f32)>, comp: Option<(P, f32, f32)> }
fn turn(p: P, a: f32) -> P { let (s, c) = a.sin_cos(); [p[0] * c - p[1] * s, p[0] * s + p[1] * c] }
fn plus(a: P, b: P) -> P { [a[0] + b[0], a[1] + b[1]] }
fn minus(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1]] }
/// Góc tự hút vào bội của 15 độ.
fn detent(a: f32) -> f32 { let k = std::f32::consts::PI / 12.0; let q = (a / k).round() * k; if (a - q).abs() < 0.022 { q } else { a } }
/// Núm quay của compa: phía trên hai chân.
/// Chỗ cầm trên chân phấn để mở hay khép khẩu độ.
fn grip(c: P, r: f32, a: f32) -> P { let (t, k) = (plus(c, turn([r, 0.0], a)), knob(c, r, a)); [t[0] + (k[0] - t[0]) * 0.5, t[1] + (k[1] - t[1]) * 0.5] }
fn knob(c: P, r: f32, a: f32) -> P { let h = r.mul_add(0.45, 130.0); plus(c, turn([r / 2.0, -h], a)) }

#[path = "day.rs"] mod day;
pub struct App {
    /// tên đặt cho file bài khi lưu lần đầu; cỡ chữ và số dòng trống khi chép đề
    want: Option<String>, tex: (u8, u8), /// PDF đang được lưu ở luồng riêng
    exp: Option<std::sync::mpsc::Receiver<(std::io::Result<()>, PathBuf)>>,
    d: day::Day, pub(crate) lab: lab_ui::Lab, xyz: oxyz_ui::Xyz, thpt: bieudo_ui::Thpt, to: to_ui::To,
    pub entry: Option<Entry>, pub typed: std::collections::HashMap<Ask, String>, load: Loader, /// ảnh hỏng, khỏi thử lại
    bad: Vec<u32>, thumb_ok: Vec<u32>, asked: Vec<(u32, u32)>, lesson: u32, /// PDF hiện như bảng xanh phấn trắng, hay như giấy
    letter: u8, tip: u8, /// tự bắt vào điểm có sẵn khi kê thước, đặt compa, kéo hình
    bat: bool, board_pdf: bool, pdf: Option<(PathBuf, usize)>, /// chỉ gạch một dải sát đường biên
    edge: bool, trace: Vec<u32>, run_id: u32, run_hold: bool,
    /// điểm dựng hình mà kim, chân phấn hay thước đang bắt vào
    hits: Vec<P>, snd: Option<crate::audio::Sound>, heard: (P, i64),
    pub hwnd: HWND, pub g: Gpu, b: Board, v: View, freq: f64, hz: f32, pub s: f32,
    /// Trang đang mở nằm ở `b`; chỗ của nó trong `l.pages` để trống cho tới khi đổi trang.
    l: Lesson, p: usize, saver: Option<Saver>, stale: Vec<u32>, glide_y: f32, glide_f: f32, glide_t: i64, thumbs: std::collections::HashMap<u32, Tex>, thumb_dirty: bool, last_edit: i64,
    tool: Tool, /// khối vừa vẽ bằng công cụ đang chọn, kéo và xoay được ngay
    vua: Option<u32>, /// đang mở bảng âm thanh
    tieng: bool, cd: chidan::ChiDan, shape: T, line: u8, got: Vec<u32>, erase: u8, ch: chon::Chon, sel: Vec<u32>, /// tên điểm viết tay đang đi theo hình được nhấc
    ten: Vec<bangphan::ten::Ten>, clip: Vec<(u8, u8, u32, Rect, Vec<Seg>)>, clip_seq: u32, gear: Gear, laser: Vec<(P, i64)>, hover: Option<P>,
    slots: [Slot; 10], cur: usize, pub pop: Option<Panel>, pbtns: Vec<Btn>, pop_dirty: bool, drag: Drag,
    btns: Vec<Btn>, seps: Vec<[f32; 3]>, bar: Panel, hud: Panel, strip: Option<Panel>, sbtns: Vec<Btn>, side: Option<Panel>, side_on: bool, side_y: f32, side_add: Btn,
    msg: Option<(Panel, String)>, ui: bool, pub bar_dirty: bool, hud_dirty: bool, hud_t: i64, stats: bool, note: String,
    pub dirty: bool, more: bool, bench: Option<Bench>, gaps: Vec<f32>, lat: Vec<f32>, work: Vec<f32>, last_present: i64, newest: i64, pen_seen: u8, cursor_key: (u8, u8, u8, u32),
}

/// Một ô bút: loại đầu bút, màu, cỡ (nửa bề rộng nét) và mức thanh đậm riêng.
#[derive(Clone, Copy)]
struct Slot { color: u8, base: f32, feel: Feel, dash: u8 }
const DASHES: [&str; 4] = ["Liền", "Đứt", "Chấm", "Chấm gạch"];
const fn slot(color: u8, base: f32, kind: u8, contrast: f32) -> Slot { Slot { color, base, dash: 0, feel: Feel { contrast, direction: false, kind } } }
const SLOTS: [Slot; 10] = [slot(WHITE, 2.2, 0, 0.6), slot(WHITE, 3.4, 0, 0.6), slot(WHITE, 6.0, 0, 0.6), slot(YELLOW, 2.2, 0, 0.6), slot(YELLOW, 3.4, 0, 0.6),
    slot(CYAN, 2.2, 0, 0.6), slot(CYAN, 3.4, 0, 0.6), slot(7, 3.4, 0, 0.6), slot(WHITE, 5.0, CHISEL, 0.4), slot(YELLOW, 14.0, MARKER, 0.0)];
/// Số dòng trống chừa sẵn sau mỗi câu khi chép đề.
const BLANKS: [u32; 4] = [2, 5, 10, 20];
const SIZE_MIN: f32 = 0.8;
const SIZE_MAX: f32 = 20.0;
fn conf() -> std::path::PathBuf { std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir).join("BangPhan-but.txt") }
fn load_slots() -> [Slot; 10] {
    let mut o = SLOTS; let Ok(t) = std::fs::read_to_string(conf()) else { return o };
    for (q, l) in o.iter_mut().zip(t.lines()) {
        let v: Vec<f32> = l.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        if let [c, b, k, t, d, ref z @ ..] = v[..] { if (0.0..30.0).contains(&c) && (0.0..5.0).contains(&k) && b.is_finite() && t.is_finite() {
            *q = Slot { dash: z.first().map_or(0, |z| z.clamp(0.0, 3.0) as u8), color: tron(c as u8, z.get(1).map_or(0, |z| z.clamp(0.0, 7.0) as u8)), base: b.clamp(SIZE_MIN, SIZE_MAX), feel: Feel { contrast: t.clamp(0.0, 1.0), direction: d > 0.5, kind: k as u8 } };
        } }
    }
    o
}
/// Nét của một trang, đủ để dựng PDF ở luồng khác.
type Ink = (Vec<Seg>, Vec<Stroke>);
fn export_pdf(v: Vec<Ink>, im: &[std::sync::Arc<Vec<u8>>], white: bool, f: &Path) -> std::io::Result<()> {
    unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED); } let wic = unsafe { wic() }.ok(); let mut docs: std::collections::HashMap<u32, Option<mopdf::Doc>> = Default::default(); let v: Vec<Board> = v.into_iter().map(|(segs, strokes)| { let mut b = Board::default(); b.segs = segs; b.strokes = strokes; b }).collect(); let v: Vec<&Board> = v.iter().collect();
    let d = pdf::export(&v, if white { pdf::Paper::White } else { pdf::Paper::Board }, &COLORS, |i| { let d = im.get(i as usize)?;
        if let Some((doc, n)) = mopdf::read_entry(d) {
            let (w, h, mut px) = docs.entry(doc).or_insert_with(|| im.get(doc as usize).and_then(|d| mopdf::open_entry(d).ok())).as_ref()?.page(n as usize, 1650, !white)?; if !white { pdf::on_board(w, &mut px); }
            let jpg = wic.as_ref().and_then(|c| unsafe { pack(c, w, h, &px, false) }.ok()).unwrap_or_default(); return Some(pdf::Pic::Full(w, h, px.chunks_exact(4).flat_map(|p| [p[2], p[1], p[0]]).collect(), jpg));
        }
        if let Some((w, h, c)) = pdf::jpeg_size(d) { return Some(pdf::Pic::Jpeg(w, h, c, d.to_vec())); } let (w, h, mut px) = unsafe { decode(wic.as_ref()?, d, 4096) }.ok()?; pdf::straight(&mut px); Some(pdf::Pic::Rgba(w, h, px)) });
    std::fs::write(f, d)
}
fn pdf_conf() -> std::path::PathBuf { conf().with_file_name("BangPhan-pdf.txt") }
fn sound_conf() -> std::path::PathBuf { conf().with_file_name("BangPhan-tieng.txt") }
fn load_sound() -> Option<crate::audio::Sound> { let v: Vec<u8> = std::fs::read_to_string(sound_conf()).unwrap_or_default().split_whitespace().filter_map(|x| x.parse().ok()).collect(); let (o, a, b) = if let [o, a, b] = v[..] { (o != 0, [50, 75, 100][a.min(2) as usize], b.min(2)) } else if let [o, a, b, _] = v[..] { (o != 0, a.min(100), b.min(2)) } else { (true, 75, 0) }; crate::audio::Sound::new(o, a, b).ok() }
fn load_tex() -> (u8, u8) { let v: Vec<u8> = std::fs::read_to_string(conf().with_file_name("BangPhan-de.txt")).unwrap_or_default().split_whitespace().filter_map(|x| x.parse().ok()).collect(); if let [a, b] = v[..] { (a.min(2), b.min(3)) } else { (1, 1) } }
fn save_slots(v: &[Slot; 10]) {
    let t: String = v.iter().map(|q| format!("{} {} {} {} {} {} {}\n", mau_so(q.color), q.base, q.feel.kind, q.feel.contrast, q.feel.direction as u8, q.dash, muc(q.color))).collect(); let _ = std::fs::write(conf(), t);
}
/// Nét mẫu: đưa lên nhẹ, kéo xuống mạnh, để thấy rõ thanh đậm.
fn sample(q: &Slot, x0: f32, x1: f32, y: f32, amp: f32, k: f32) -> Vec<Seg> {
    let n = 60; let pts: Vec<Pt> = (0..=n).map(|i| { let t = i as f32 / n as f32; let a = t * 12.0; Pt { x: x0 + (x1 - x0) * t, y: y - amp * a.sin(), p: 0.5 - 0.32 * a.cos() } }).collect();
    let mut b = Builder::new(q.base * k, q.feel, pts[0]).dashed(q.dash); let mut o = vec![]; for p in &pts[1..] { b.push(*p, &mut o); } o.push(b.tail()); o
}
pub const BAR: [f32; 4] = [0.969, 0.973, 0.98, 1.0];
pub const LINE: [f32; 4] = [0.85, 0.86, 0.88, 1.0];
pub const TXT: [f32; 4] = [0.13, 0.14, 0.16, 1.0];
pub const SUB: [f32; 4] = [0.36, 0.38, 0.42, 1.0];
pub const SEL: [f32; 4] = [0.85, 0.91, 0.98, 1.0];
pub const ACC: [f32; 4] = [0.04, 0.38, 0.77, 1.0];

/// Tên và nhóm các công cụ hình, theo thứ tự trên hàng nút.
const SHAPES: [(T, &str); 33] = [(T::Move, "Di chuyển"), (T::Seg, "Đoạn thẳng"), (T::Line, "Đường thẳng"), (T::Flip, "Liền/đứt"), (T::Circle, "Tròn"), (T::Circle3, "Qua 3 điểm"), (T::Tri, "Tam giác"), (T::Iso, "Cân"), (T::Equi, "Đều"), (T::RightTri, "Vuông"),
    (T::Square, "H.vuông"), (T::Rect, "Chữ nhật"), (T::Rhomb, "Thoi"), (T::Para, "Bình hành"), (T::Trap, "Thang"), (T::Hexa, "Lục giác"),
    (T::Tangent, "Tiếp tuyến"), (T::Perp, "Vuông góc"), (T::Parallel, "Song song"), (T::Mid, "Trung điểm"), (T::Alt, "Đ.cao"), (T::Med, "Tr.tuyến"), (T::Bis, "Ph.giác"), (T::InC, "Nội tiếp"), (T::OutC, "Ngoại tiếp"),
    (T::MarkR, "Góc vuông"), (T::MarkA, "Góc"), (T::MarkE, "Bằng nhau"), (T::Dot, "Điểm"), (T::Trace, "Vết"), (T::Locus, "Quỹ tích"), (T::Run, "Chạy"), (T::Name, "Đặt tên")];
const SOLIDS: [(T, &str); 24] = [(T::Spin, "Xoay"), (T::Move, "Di chuyển"),
    (T::Pyr3, "S.ABC"), (T::Pyr4, "S.ABCD"), (T::Pyr3P, "SA⊥(ABC)"), (T::Pyr4P, "SA⊥(ABCD)"), (T::Tetra, "Tứ diện đều"), (T::Prism, "Lăng trụ"), (T::Box, "Hộp"),
    (T::Cube, "Lập phương"), (T::Cone, "Nón"), (T::Cyl, "Trụ"), (T::Ball, "Cầu"), (T::Dot, "Điểm"), (T::Seg, "Đoạn thẳng"), (T::Line, "Đường thẳng"), (T::Mid, "Trung điểm"), (T::Perp, "⊥ đường"),
    (T::Drop, "⊥ mặt phẳng"), (T::Cut, "Thiết diện"), (T::Plane, "Mặt phẳng"), (T::Flip, "Liền/đứt"), (T::Run, "Chạy"), (T::Name, "Đặt tên")];
fn hint(t: T, got: usize) -> &'static str {
    match (t, got) {
        (T::Move, _) => "Kéo đỉnh: sửa hình. Kéo cạnh: dời hình", (T::Seg, 0) => "Chọn điểm đầu rồi chọn điểm cuối, hoặc kéo từ điểm đầu đến điểm cuối", (T::Seg | T::Line, 1..) => "Chọn điểm thứ hai", (T::Line, _) => "Kéo để đặt đường thẳng. Kéo sát điểm có sẵn: đi qua điểm đó", (T::Circle, _) => "Kéo khung từ trên xuống. Bắt đầu tại điểm có sẵn: điểm đó là tâm", (T::Circle3, _) => "Chọn 3 điểm",
        (T::Tri | T::Iso | T::Equi | T::RightTri | T::Square | T::Rect | T::Rhomb | T::Para | T::Trap | T::Hexa, _) => "Kéo khung từ góc trên trái xuống góc dưới phải",
        (T::Tangent, 0) => "Chọn điểm nằm ngoài hoặc trên đường tròn", (T::Tangent, _) => "Chọn đường tròn", (T::Perp | T::Parallel, 0) => "Chọn điểm", (T::Perp | T::Parallel, _) => "Chọn đường thẳng",
        (T::Mid, 0) => "Chọn đoạn thẳng hoặc hai điểm", (T::Mid, _) => "Chọn điểm thứ hai", (T::Alt | T::Med | T::Bis, _) => "Bấm trong tam giác, gần đỉnh cần kẻ", (T::InC | T::OutC, _) => "Bấm trong tam giác",
        (T::MarkR, _) => "Bấm trong góc", (T::MarkA, _) => "Bấm trong góc. Bấm lại: 1, 2, 3 cung", (T::MarkE, _) => "Bấm vào cạnh. Bấm lại: 1, 2, 3 vạch",
        (T::Spin, _) => "Kéo đỉnh: mở rộng hình. Kéo chỗ khác: xoay", (T::Flip, _) => "Bấm vào cạnh để đổi nét liền, nét đứt. Bấm lại: tự động",
        (T::Cut, 0) => "Chọn 3 điểm của mặt phẳng cắt", (T::Cut, 1) => "Chọn điểm thứ hai", (T::Cut, _) => "Chọn điểm thứ ba",
        (T::Plane, 0) => "Chọn 3 điểm của mặt phẳng", (T::Plane, 1) => "Chọn điểm thứ hai", (T::Plane, _) => "Chọn điểm thứ ba",
        (T::Drop, 0) => "Chọn điểm kẻ đường vuông góc", (T::Drop, 1) => "Chọn điểm thứ nhất của mặt phẳng", (T::Drop, 2) => "Chọn điểm thứ hai của mặt phẳng", (T::Drop, _) => "Chọn điểm thứ ba của mặt phẳng",
        (T::Name, _) => "Chọn chữ, rồi bấm vào điểm",
        (T::Dot, _) => "Bấm để lấy điểm trên bảng, trên đoạn thẳng hoặc trên đường tròn", (T::Trace, _) => "Chọn điểm cần để lại vết, rồi di chuyển hình. Chọn lại: tắt", (T::Locus, _) => "Chọn điểm cần tìm quỹ tích", (T::Run, _) => "Chọn điểm trên đoạn thẳng hoặc đường tròn. Bấm ra bảng: dừng",
        (T::Axes, _) => "Bấm hoặc kéo khung để vẽ hệ trục", (T::Half, _) => "Kéo qua hai điểm để kẻ đường thẳng. Bấm vào nửa mặt phẳng cần gạch bỏ", _ => "Bấm hoặc kéo khung để vẽ khối", 
    }
}

/// Biểu tượng nét mảnh trong khung 20 × 20.
unsafe fn icon(p: &Paint, a: Act, x: f32, y: f32, k: f32, c: [f32; 4]) {
    let l = |v: &[[f32; 2]]| { let q: Vec<[f32; 2]> = v.iter().map(|q| [x + q[0] * k, y + q[1] * k]).collect(); p.poly(&q, 1.4 * k, c); };
    let o = |a: f32, b: f32, r: f32| p.ring(x + a * k, y + b * k, r * k, 1.4 * k, c); let d = |a: f32, b: f32| p.dot(x + a * k, y + b * k, 1.9 * k, c);
    match a {
        Act::Magnet => { l(&[[3.5, 3.], [3.5, 10.], [5.4, 14.6], [10., 16.5], [14.6, 14.6], [16.5, 10.], [16.5, 3.], [12.5, 3.], [12.5, 10.], [10., 12.5], [7.5, 10.], [7.5, 3.], [3.5, 3.]]); l(&[[3.5, 6.5], [7.5, 6.5]]); l(&[[12.5, 6.5], [16.5, 6.5]]); }
        Act::Tool(Tool::To) | Act::To(_) => to_ui::icon(p, a, x, y, k, c),
        Act::Tool(Tool::Stat) => bieudo_ui::icon(255, &l, &o, &d), Act::Bd(k) => bieudo_ui::icon(k, &l, &o, &d),
        Act::Undo => { l(&[[4., 7.], [12., 7.], [15.5, 8.6], [16.5, 11.5], [15.5, 14.4], [12., 16.], [7., 16.]]); l(&[[8., 3.], [4., 7.], [8., 11.]]); }
        Act::Redo => { l(&[[16., 7.], [8., 7.], [4.5, 8.6], [3.5, 11.5], [4.5, 14.4], [8., 16.], [13., 16.]]); l(&[[12., 3.], [16., 7.], [12., 11.]]); }
        Act::Menu => for t in [5., 10., 15.] { l(&[[3., t], [17., t]]); },
        Act::Side => { l(&[[3., 3.], [17., 3.], [17., 17.], [3., 17.], [3., 3.]]); l(&[[8., 3.], [8., 17.]]); }
        Act::Pen => { l(&[[12.4, 2.6], [15.6, 5.8], [8., 13.4], [4., 14.2], [4.8, 10.2], [12.4, 2.6]]); l(&[[10.2, 4.8], [13.4, 8.]]); l(&[[2., 18.], [5., 16.6], [8., 18.], [11., 16.6], [14., 18.], [17., 16.6]]); }
        Act::HuongDan => { o(10., 10., 8.); l(&[[7.4, 7.8], [8., 6.2], [10., 5.4], [12., 6.2], [12.5, 7.9], [11.4, 9.6], [10., 10.6], [10., 12.]]); p.dot(x + 10. * k, y + 14.6 * k, 1.1 * k, c); }
        Act::Hide => l(&[[4., 13.], [10., 7.], [16., 13.]]),
        Act::Image => { l(&[[2., 4.], [18., 4.], [18., 16.], [2., 16.], [2., 4.]]); l(&[[3., 14.], [7.5, 9.], [11., 13.], [13.5, 10.5], [17., 14.]]); d(13.5, 7.); }
        Act::Tool(Tool::Eraser) | Act::EraseSize(_) => { l(&[[8., 16.5], [3., 11.5], [11.5, 3.], [17., 8.5], [9., 16.5], [17., 16.5]]); l(&[[7., 7.5], [12.5, 13.]]); if let Act::EraseSize(1) = a { l(&[[1.5, 1.5], [6., 1.5]]); l(&[[1.5, 4.5], [4., 4.5]]); } }
        Act::CoTay => {}
        Act::Tool(Tool::Select) => chon::icon(p, chon::KHUNG, x, y, k, c), Act::Chon(q) => chon::icon(p, q, x, y, k, c),
        Act::Tool(Tool::Shape) => { l(&[[2., 17.], [8., 6.], [14., 17.], [2., 17.]]); o(13., 7., 4.5); }
        Act::Tool(Tool::Solid) => { l(&[[2.5, 14.5], [8.5, 17.5], [17.5, 13.], [10., 2.5], [2.5, 14.5]]); l(&[[10., 2.5], [8.5, 17.5]]); for i in 0..4 { let t = i as f32 * 0.27; l(&[[2.5 + 15. * t, 14.5 - 1.5 * t], [2.5 + 15. * (t + 0.15), 14.5 - 1.5 * (t + 0.15)]]); } }
        Act::Tool(Tool::Oxy) => oxy_ui::icon_lon(p, false, x, y, k, c), Act::Oxy => oxy_ui::icon_lon(p, true, x, y, k, c),
        Act::Tool(Tool::Plot) => { l(&[[2., 16.], [18., 16.]]); l(&[[5., 18.], [5., 2.]]); let v: Vec<P> = (0..=12).map(|i| { let t = i as f32 / 12.0 * 2.0 - 1.0; [11. + 5.5 * t, 13. - 9.0 * t * t] }).collect(); l(&v); }
        Act::System => { l(&[[7., 2.], [4.5, 4.], [4.5, 8.], [2.5, 10.], [4.5, 12.], [4.5, 16.], [7., 18.]]); for t in [4., 10., 16.] { l(&[[9., t], [18., t]]); } }
        Act::Corners => { l(&[[3., 16.], [6., 4.], [17., 9.], [14., 17.], [3., 16.]]); for q in [[3., 16.], [6., 4.], [17., 9.], [14., 17.]] { d(q[0], q[1]); } }
        Act::Edge => { l(&[[2., 6.], [18., 6.]]); for t in [3., 7., 11., 15.] { l(&[[t, 6.], [t - 2., 11.]]); } }
        Act::Tool(Tool::Gear) | Act::Compass => { l(&[[10., 2.], [10., 5.]]); l(&[[10., 5.], [4., 17.]]); l(&[[10., 5.], [16., 17.]]); l(&[[6.6, 12.], [10., 13.2], [13.4, 12.]]); }
        Act::Ruler => { l(&[[1., 6.5], [19., 6.5], [19., 13.5], [1., 13.5], [1., 6.5]]); for t in [5., 8.3, 11.6, 15.] { l(&[[t, 6.5], [t, 9.5]]); } }
        Act::Protractor => { let v: Vec<[f32; 2]> = (0..=14).map(|i| { let t = std::f32::consts::PI * i as f32 / 14.0; [10. + 8.5 * t.cos(), 14. - 8.5 * t.sin()] }).collect(); l(&v); l(&[[1.5, 14.], [18.5, 14.]]); l(&[[10., 14.], [13.5, 8.]]); }
        Act::Rows(n) => { l(&[[3., 4.], [17., 4.]]); l(&[[3., 16.], [17., 16.]]); if n != 0 { l(&[[6.5, 10.], [13.5, 10.]]); } if n > 0 { l(&[[10., 6.5], [10., 13.5]]); } if n == 0 { l(&[[7., 7.], [10., 9.4], [13., 7.]]); l(&[[7., 13.], [10., 10.6], [13., 13.]]); } }
        Act::Tool(Tool::Space) => { l(&[[3., 3.], [17., 3.]]); l(&[[3., 17.], [17., 17.]]); l(&[[10., 6.], [10., 14.]]); l(&[[7.5, 8.], [10., 5.8], [12.5, 8.]]); l(&[[7.5, 12.], [10., 14.2], [12.5, 12.]]); }
        Act::Sound => { l(&[[3., 8.], [6., 8.], [10., 4.], [10., 16.], [6., 12.], [3., 12.], [3., 8.]]); for (r, a) in [(3.5, 0.75f32), (6.5, 0.85)] { let v: Vec<P> = (0..=8).map(|i| { let t = -a + 2.0 * a * i as f32 / 8.0; [11.0 + r * t.cos(), 10.0 + r * t.sin()] }).collect(); l(&v); } }
        Act::Tool(Tool::Laser) => { p.dot(x + 5. * k, y + 15. * k, 3.0 * k, [0.88, 0.12, 0.12, 1.0]); l(&[[9., 11.], [17., 3.]]); }
        Act::SelDel => { l(&[[3., 5.], [17., 5.]]); l(&[[5., 5.], [6., 17.], [14., 17.], [15., 5.]]); l(&[[8., 5.], [8., 2.7], [12., 2.7], [12., 5.]]); }
        Act::SelCopy => { l(&[[3., 3.], [12., 3.], [12., 12.], [3., 12.], [3., 3.]]); l(&[[14.5, 8.], [17., 8.], [17., 17.], [8., 17.], [8., 14.5]]); }
        Act::SelColor => { l(&[[10., 2.5], [15.5, 11.], [14.5, 15.], [10., 17.], [5.5, 15.], [4.5, 11.], [10., 2.5]]); }
        Act::Line(0) => l(&[[2., 10.], [18., 10.]]), Act::Line(1) => for t in [2., 8., 14.] { l(&[[t, 10.], [t + 3.5, 10.]]); }, Act::Line(_) => { l(&[[2., 10.], [18., 10.]]); l(&[[13.5, 6.], [18., 10.], [13.5, 14.]]); }
        Act::Shape(t) => match t {
            T::Spin => { let v: Vec<P> = (0..=14).map(|i| { let t = -0.6 + i as f32 / 14.0 * 5.2; [10. + 7. * t.cos(), 10. + 7. * t.sin()] }).collect(); l(&v); l(&[[2.2, 1.6], [2.8, 6.9], [7.6, 5.2]]); }
            T::Pyr3 | T::Pyr3P | T::Tetra => { let s = if t == T::Pyr3P { [3., 2.] } else { [10., 2.] }; l(&[[3., 14.], [10., 18.], [17., 13.], s, [3., 14.]]); l(&[s, [10., 18.]]); }
            T::Pyr4 | T::Pyr4P => { let s = if t == T::Pyr4P { [6., 2.] } else { [10., 2.] }; l(&[s, [2., 17.], [13., 17.], [18., 12.], s]); l(&[s, [13., 17.]]); }
            T::Prism => { l(&[[3., 5.], [9., 8.], [17., 4.], [3., 5.], [3., 14.], [9., 17.], [17., 13.], [17., 4.]]); l(&[[9., 8.], [9., 17.]]); }
            T::Box | T::Cube => { let w = if t == T::Box { 18. } else { 16. }; l(&[[2., 7.], [w - 4., 7.], [w - 4., 17.], [2., 17.], [2., 7.], [6., 3.], [w, 3.], [w, 13.], [w - 4., 17.]]); l(&[[w - 4., 7.], [w, 3.]]); }
            T::Cone | T::Cyl => { let e = |y: f32, a: f32, b: f32| -> Vec<P> { (0..=20).map(|i| { let t = a + (b - a) * i as f32 / 20.0; [10. + 7. * t.cos(), y + 2.4 * t.sin()] }).collect() }; let pi = std::f32::consts::PI; l(&e(15., 0.0, pi)); if t == T::Cone { l(&[[3., 15.], [10., 2.], [17., 15.]]); } else { l(&e(4.6, 0.0, 2.0 * pi)); l(&[[3., 4.6], [3., 15.]]); l(&[[17., 4.6], [17., 15.]]); } }
            T::Ball => { o(10., 10., 7.6); let v: Vec<P> = (0..=16).map(|i| { let t = i as f32 / 16.0 * std::f32::consts::PI; [10. + 7.6 * t.cos(), 10. + 2.6 * t.sin()] }).collect(); l(&v); }
            T::Cut => { l(&[[10., 2.], [2., 16.], [18., 16.], [10., 2.]]); l(&[[6.6, 8.], [15., 10.6]]); for i in 0..3 { let q = 8.4 + i as f32 * 2.4; l(&[[q, 9.2 + i as f32 * 0.7], [q - 1.6, 13.6]]); } }
            T::Plane => { l(&[[1., 13.], [6., 6.], [19., 6.], [14., 13.], [1., 13.]]); l(&[[10., 1.], [10., 9.5]]); l(&[[10., 13.], [10., 14.]]); l(&[[10., 16.], [10., 19.]]); }
            T::Drop => { l(&[[2., 16.], [6., 11.], [18., 11.], [14., 16.], [2., 16.]]); l(&[[10., 2.], [10., 13.5]]); d(10., 2.); }
            T::Flip => { l(&[[2., 7.], [18., 7.]]); for i in 0..4 { l(&[[2. + i as f32 * 4.4, 13.], [4.6 + i as f32 * 4.4, 13.]]); } }
            T::Name => { l(&[[3., 17.], [9., 3.], [15., 17.]]); l(&[[5.2, 12.], [12.8, 12.]]); d(17., 4.); }
            T::Dot => { p.dot(x + 10. * k, y + 10. * k, 3.6 * k, c); }
            T::Trace => { for (i, q) in [[3., 15.], [5.5, 11.], [9., 8.], [13., 6.5]].iter().enumerate() { p.dot(x + q[0] * k, y + q[1] * k, (0.9 + 0.3 * i as f32) * k, c); } o(17., 6., 2.6); }
            T::Locus => { let v: Vec<P> = (0..=20).map(|i| { let t = i as f32 / 20.0 * std::f32::consts::TAU; [10. + 8. * t.cos(), 10. + 5.5 * t.sin()] }).collect(); l(&v); d(15.6, 6.); }
            T::Run => l(&[[6., 4.], [15., 10.], [6., 16.], [6., 4.]]),
            T::Axes => { l(&[[2., 13.], [18., 13.]]); l(&[[15., 10.], [18., 13.], [15., 16.]]); l(&[[7., 18.], [7., 2.]]); l(&[[4., 5.], [7., 2.], [10., 5.]]); }
            T::Half => { l(&[[2., 5.], [16., 18.]]); for t in [0.0, 4.0, 8.0] { l(&[[5. + t, 7.8 + t * 0.93], [11. + t, 4. + t * 0.93]]); } }
            T::Move => { l(&[[5., 3.], [5., 16.], [8.4, 12.8], [10.8, 17.6], [13., 16.5], [10.6, 11.8], [15., 11.4], [5., 3.]]); }
            T::Seg => { l(&[[3., 16.], [17., 4.]]); d(3., 16.); d(17., 4.); } T::Line => { l(&[[1., 17.7], [19., 2.3]]); }
            T::Circle => { o(10., 10., 7.5); d(10., 10.); } T::Circle3 => { o(10., 10., 7.); d(3.6, 7.2); d(16.4, 7.2); d(10., 17.); }
            T::Tri => l(&[[2., 16.], [7., 3.], [18., 16.], [2., 16.]]), T::Iso => { l(&[[4., 17.], [10., 2.], [16., 17.], [4., 17.]]); l(&[[5.4, 9.], [8.4, 10.2]]); l(&[[14.6, 9.], [11.6, 10.2]]); }
            T::Equi => { l(&[[2., 16.], [10., 2.5], [18., 16.], [2., 16.]]); l(&[[4.7, 8.4], [7.3, 10.]]); l(&[[15.3, 8.4], [12.7, 10.]]); l(&[[10., 14.4], [10., 17.6]]); }
            T::RightTri => { l(&[[3., 3.], [3., 17.], [18., 17.], [3., 3.]]); l(&[[3., 13.], [7., 13.], [7., 17.]]); }
            T::Square => l(&[[3., 3.], [17., 3.], [17., 17.], [3., 17.], [3., 3.]]), T::Rect => l(&[[1., 5.], [19., 5.], [19., 15.], [1., 15.], [1., 5.]]), T::Rhomb => l(&[[10., 2.], [17., 10.], [10., 18.], [3., 10.], [10., 2.]]),
            T::Para => l(&[[6., 5.], [19., 5.], [14., 15.], [1., 15.], [6., 5.]]), T::Trap => l(&[[6., 5.], [14., 5.], [19., 15.], [1., 15.], [6., 5.]]), T::Hexa => l(&[[6., 3.], [14., 3.], [18., 10.], [14., 17.], [6., 17.], [2., 10.], [6., 3.]]),
            T::Tangent => { o(7., 10., 5.); l(&[[3., 2.4], [19., 10.], [3., 17.6]]); } T::Perp => { l(&[[2., 16.], [18., 16.]]); l(&[[10., 3.], [10., 16.]]); l(&[[10., 12.5], [13.5, 12.5], [13.5, 16.]]); }
            T::Parallel => { l(&[[2., 13.], [15., 3.]]); l(&[[5., 17.], [18., 7.]]); } T::Mid => { l(&[[2., 10.], [18., 10.]]); d(10., 10.); l(&[[5.5, 7.5], [5.5, 12.5]]); l(&[[14.5, 7.5], [14.5, 12.5]]); }
            T::Alt => { l(&[[2., 16.], [7., 3.], [18., 16.], [2., 16.]]); l(&[[7., 3.], [7., 16.]]); l(&[[7., 13.], [10., 13.], [10., 16.]]); }
            T::Med => { l(&[[2., 16.], [7., 3.], [18., 16.], [2., 16.]]); l(&[[7., 3.], [10., 16.]]); d(10., 16.); } T::Bis => { l(&[[2., 17.], [8., 3.]]); l(&[[2., 17.], [18., 17.]]); l(&[[2., 17.], [15., 8.]]); }
            T::InC => { l(&[[1., 17.], [10., 2.], [19., 17.], [1., 17.]]); o(10., 12., 4.6); } T::OutC => { o(10., 10., 8.); l(&[[3.4, 14.5], [10., 2.], [16.6, 14.5], [3.4, 14.5]]); }
            T::MarkR => { l(&[[4., 3.], [4., 16.], [17., 16.]]); l(&[[4., 10.], [10., 10.], [10., 16.]]); } T::MarkA => { l(&[[15., 3.], [3., 16.], [18., 16.]]); l(&[[8.5, 10.], [10.6, 12.6], [11., 16.]]); }
            T::MarkE => { l(&[[2., 10.], [18., 10.]]); l(&[[8.5, 6.], [8.5, 14.]]); l(&[[11.5, 6.], [11.5, 14.]]); }
            _ => oxy_ui::icon(p, t, x, y, k, c),
        },
        _ => { day::icon_day(p, a, x, y, k, c); lab_ui::icon(a, &l, &o); oxyz_ui::icon(a, &l, &o, &d); }
    }
}
fn exe_dir() -> PathBuf { std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_default() }
fn recent_file() -> PathBuf { conf().with_file_name("BangPhan-gan-day.txt") }
fn recents() -> Vec<PathBuf> { std::fs::read_to_string(recent_file()).unwrap_or_default().lines().map(PathBuf::from).filter(|p| p.exists()).take(8).collect() }
fn remember(p: &Path) { let mut v = recents(); v.retain(|q| q != p); v.insert(0, p.to_path_buf()); v.truncate(8); let _ = std::fs::write(recent_file(), v.iter().map(|p| format!("{}\n", p.display())).collect::<String>()); }
unsafe fn lesson_dir() -> PathBuf {
    let d = SHGetKnownFolderPath(&FOLDERID_Documents, KF_FLAG_DEFAULT, None).ok().map(|p| { let s = p.to_string().unwrap_or_default(); windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as _)); PathBuf::from(s) }).filter(|p| !p.as_os_str().is_empty()).unwrap_or_else(std::env::temp_dir).join("Bảng phấn");
    // Windows có thể chặn app lạ ghi vào Documents (chống mã độc tống tiền): khi đó lưu vào AppData
    let ok = |d: &Path| { let t = d.join("thu-ghi.tmp"); std::fs::create_dir_all(d).and_then(|_| std::fs::write(&t, b"x")).and_then(|_| std::fs::remove_file(&t)).is_ok() };
    if ok(&d) { return d; }
    if let Some(e) = std::env::var_os("LOCALAPPDATA").map(|e| PathBuf::from(e).join("BangPhan")).filter(|e| ok(e)) { return e; } d
}
fn stem(p: &Path) -> String { p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default() }
/// Cạnh ảnh con trỏ viên phấn: nhỏ, vừa, to.
const TIPS: [f32; 3] = [32.0, 44.0, 76.0];
fn face_conf() -> PathBuf { conf().with_file_name("BangPhan-bang.txt") }
fn name_conf() -> PathBuf { conf().with_file_name("BangPhan-ten.txt") }
fn cho_conf() -> PathBuf { conf().with_file_name("BangPhan-cho-nhan.txt") }
fn bat_conf() -> PathBuf { conf().with_file_name("BangPhan-bat-diem.txt") }
fn tip_conf() -> PathBuf { conf().with_file_name("BangPhan-con-tro.txt") }
fn load_face() -> Option<Face> { let v: Vec<u8> = std::fs::read_to_string(face_conf()).ok()?.split_whitespace().filter_map(|x| x.parse().ok()).collect(); let c: [u8; 3] = v.try_into().ok()?; Some(FACES.iter().find(|f| f.1.board == c).map_or_else(|| face_of(c), |f| f.1)) }
unsafe fn make_cursor(rgba: &[u8], n: i32, hx: u32, hy: u32) -> Option<HCURSOR> {
    let mut bi = BITMAPINFO::default(); bi.bmiHeader = BITMAPINFOHEADER { biSize: 40, biWidth: n, biHeight: -n, biPlanes: 1, biBitCount: 32, ..Default::default() };
    let mut bits = std::ptr::null_mut(); let c = CreateDIBSection(None, &bi, DIB_RGB_COLORS, &mut bits, None, 0).ok()?; if bits.is_null() { return None; }
    let o = std::slice::from_raw_parts_mut(bits as *mut u8, (n * n * 4) as usize); for (d, s) in o.chunks_exact_mut(4).zip(rgba.chunks_exact(4)) { d.copy_from_slice(&[s[2], s[1], s[0], s[3]]); }
    let zero = vec![0u8; (n as usize).div_ceil(16) * 2 * n as usize]; let m = CreateBitmap(n, n, 1, 1, Some(zero.as_ptr() as _));
    let r = CreateIconIndirect(&ICONINFO { fIcon: false.into(), xHotspot: hx, yHotspot: hy, hbmMask: m, hbmColor: c }); let _ = DeleteObject(c.into()); let _ = DeleteObject(m.into()); r.ok().map(|i| HCURSOR(i.0))
}
/// Con trỏ tròn: vòng cho tẩy, chấm đỏ cho laser.
fn round_cursor(n: usize, r: f32, dot: bool) -> Vec<u8> {
    let c = n as f32 / 2.0; let mut o = vec![0u8; n * n * 4];
    for y in 0..n { for x in 0..n { let d = (x as f32 + 0.5 - c).hypot(y as f32 + 0.5 - c);
        let (q, a) = if dot { ([235, 30, 30], (r + 0.5 - d).clamp(0.0, 1.0).max(0.45 * (1.0 - (d - r) / r).clamp(0.0, 1.0))) } else { let e = (d - r).abs(); if e < 1.6 { ([255, 255, 255], (1.7 - e).min(1.0)) } else { ([0, 0, 0], 0.5 * (2.8 - e).clamp(0.0, 1.0)) } };
        o[(y * n + x) * 4..][..4].copy_from_slice(&[q[0], q[1], q[2], (a * 255.0) as u8]); } }
    o
}

type Groups = (Vec<(Vec<Seg>, u8, u8)>, Vec<(u32, Rect)>);
impl App {
    fn ms(&self, a: i64, b: i64) -> f32 { ((b - a) as f64 * 1000.0 / self.freq) as f32 }
    fn world(&self, x: f32, y: f32) -> P { [(x + self.v.ox) / self.v.zoom, (y + self.v.oy) / self.v.zoom] }
    fn screen(&self, p: P) -> P { [p[0] * self.v.zoom - self.v.ox, p[1] * self.v.zoom - self.v.oy] }
    fn px(&self, d: f32) -> f32 { d * self.s / self.v.zoom }
    pub fn left(&self) -> f32 { if self.ui && self.bench.is_none() { self.side.as_ref().map_or(0.0, |p| p.w) } else { 0.0 } }
    pub fn top(&self) -> f32 { if self.ui && self.bench.is_none() { self.bar.h + self.strip.as_ref().map_or(0.0, |p| p.h) } else { 0.0 } }
    /// Kiểu nét cho hình: chọn riêng trên hàng nút thì theo đó, không thì theo cây bút.
    fn geo_line(&self) -> u8 { if self.line > 0 { self.line } else { [0, 1, 3, 4][self.slots[self.cur].dash as usize & 3] } }
    fn pen(&self) -> Pen { let q = &self.slots[self.cur]; Pen { color: q.color, base: q.base, feel: q.feel } }
    /// Khoảng cách từ đầu trang đang viết tới đầu trang kế dưới, tính bằng điểm ảnh.
    fn span(&self, page_h: f32) -> f32 { ((page_h + GAP) * self.v.zoom).round() }
    /// Sang trang liền kề mà hình trên màn không nhảy.
    unsafe fn hop(&mut self, down: bool) -> Result<()> {
        self.flush(); let old = self.l.pages[self.p].0; if self.thumb_dirty { self.stale.push(old); self.thumb_dirty = false; }
        let (q, n) = (self.p, if down { self.p + 1 } else { self.p - 1 }); let h0 = self.v.page_h; std::mem::swap(&mut self.b, &mut self.l.pages[q].1); self.p = n; std::mem::swap(&mut self.b, &mut self.l.pages[n].1);
        self.v.page_h = page_height(self.b.bottom); let d = if down { -self.span(h0) } else { self.span(self.v.page_h) }; self.v.oy += d; let dy = d / self.v.zoom;
        // dụng cụ đứng yên trên màn hình
        if let Some(r) = &mut self.gear.ruler { r.0[1] += dy; } if let Some(r) = &mut self.gear.pro { r.0[1] += dy; } if let Some(r) = &mut self.gear.comp { r.0[1] += dy; } for q in &mut self.laser { q.0[1] += dy; } if let Some(y) = &mut self.d.che { *y += dy; }
        self.got.clear(); self.ch.dau = None; self.to_thoi(false); self.trace.clear(); if !self.sel.is_empty() { self.sel.clear(); self.open_strip()?; }
        self.g.select(self.l.pages[n].0)?; self.show_thumb(n); self.bar_dirty = true; self.hud_dirty = true; Ok(())
    }
    fn show_thumb(&mut self, p: usize) { let r = self.thumb_rect(p); let (t, b) = (self.bar.h + 8.0, self.g.h as f32 - self.hud.h - 60.0 * self.s); if r[1] < t { self.side_y = (self.side_y - (t - r[1])).max(0.0); } else if r[3] > b { self.side_y += r[3] - b; } }
    /// Trang nằm giữa màn hình là trang đang viết. Cuộn quá trang cuối đã có nét thì tự thêm trang.
    unsafe fn follow(&mut self) {
        if self.bench.is_some() || !matches!(self.drag, Drag::None | Drag::Pan(..)) { return; }
        let bottom = self.g.h as f32 - if self.ui { self.hud.h } else { 0.0 };
        if self.p + 1 == self.l.pages.len() && self.b.alive > 0 && self.v.page_h * self.v.zoom - self.v.oy < bottom - 4.0 { let u = self.l.next_uid; self.l.next_uid += 1; self.l.pages.push((u, Board::default())); self.l.order_dirty = true; self.bar_dirty = true; self.hud_dirty = true; }
        let mid = (self.top() + bottom) / 2.0;
        for _ in 0..50 { let y = mid + self.v.oy; if y > self.span(self.v.page_h) - GAP * 0.5 * self.v.zoom && self.p + 1 < self.l.pages.len() { let _ = self.hop(true); } else if y < -GAP * 0.5 * self.v.zoom && self.p > 0 { let _ = self.hop(false); } else { break; } }
    }
    /// Cuộn có đà: mỗi khung đi một phần quãng còn lại, nên lăn chuột nghe đều tay chứ không giật từng nấc.
    unsafe fn glide(&mut self) {
        let now = qpc(); let dt = if self.glide_t == 0 { 1.0 / self.hz } else { (((now - self.glide_t) as f64 / self.freq) as f32).clamp(0.001, 0.05) }; self.glide_t = now;
        let mut step = self.glide_y * (1.0 - (-dt / 0.055).exp()); if self.glide_y.abs() < 1.0 { step = self.glide_y; } self.glide_y -= step;
        let want = step + self.glide_f; let n = want.round(); self.glide_f = want - n; let y0 = self.v.oy; let p0 = self.p; self.v.oy += n; self.clamp_view();
        if self.glide_y == 0.0 || (n != 0.0 && self.p == p0 && self.v.oy == y0) { self.glide_y = 0.0; self.glide_f = 0.0; self.glide_t = 0; }
    }
    fn clamp_view(&mut self) {
        unsafe { self.follow(); }
        let (w, h) = (self.g.w as f32, self.g.h as f32); let pw = PAGE_W * self.v.zoom; let l = self.left(); let t = self.top();
        self.v.ox = if pw <= w - l { -(l + (w - l - pw) / 2.0) } else { self.v.ox.clamp(-l, pw - w) }.round();
        let (top, end) = (if self.p > 0 && self.bench.is_none() { -1e9 } else { -t }, if self.p + 1 < self.l.pages.len() && self.bench.is_none() { 1e9 } else { (self.v.page_h * self.v.zoom - h * 0.6).max(-t) }); self.v.oy = self.v.oy.clamp(top, end).round(); self.dirty = true;
        unsafe { self.cursor(); }
    }
    fn fit(&mut self) { self.v.zoom = ((self.g.w as f32 - self.left()) / PAGE_W).clamp(0.2, 4.0); self.clamp_view(); }
    fn grow(&mut self) { self.v.page_h = self.v.page_h.max(page_height(self.b.bottom)); }

    /// Con trỏ là viên phấn đúng màu ô bút đang chọn. Windows tự vẽ con trỏ nên nó không trễ theo app.
    unsafe fn cursor(&mut self) {
        let t = match self.tool { Tool::Eraser => 1, Tool::Select => 2, Tool::Space => 3, Tool::Laser => 4, Tool::Stat => 2, Tool::Plot if self.thpt.lg => 2, Tool::Shape | Tool::Plot | Tool::Solid | Tool::Oxy if matches!(self.shape, T::Move | T::Spin | T::OMove) => 2, Tool::Ly if self.ly_dang() && self.lab.pick == lab_ui::Pick::Trong => 2, _ => 0 };
        let r = if t == 1 { (self.erase_px() * 4.0) as u32 } else { (self.s * 100.0) as u32 }; let key = (t, if t == 0 { self.slots[self.cur].color } else { 0 }, self.tip, r);
        let mut c = CUR.with(|c| c.get());
        if key != self.cursor_key || c.0.is_invalid() {
            let old = c.0; let custom = matches!(self.cursor_key.0, 0 | 1 | 4) && !old.is_invalid(); let s = self.s;
            let new = match t {
                0 => { let n = ((TIPS[self.tip as usize] * s).round() as usize).clamp(24, 200); let q = COLORS[mau_so(self.slots[self.cur].color) as usize]; make_cursor(&chalk_cursor(n, n as f32 / 76.0, [q[0], q[1], q[2]]), n as i32, (CHALK_TIP[0] * n as f32) as u32, (CHALK_TIP[1] * n as f32) as u32) }
                1 | 4 => { let r = if t == 1 { self.erase_px() } else { 5.0 * s }; let n = ((r * 2.0 + 8.0) as usize).div_ceil(2) * 2; make_cursor(&round_cursor(n, r, t == 4), n as i32, n as u32 / 2, n as u32 / 2) }
                3 => LoadCursorW(None, IDC_SIZENS).ok(), _ => LoadCursorW(None, IDC_ARROW).ok(),
            };
            c.0 = new.or(LoadCursorW(None, IDC_ARROW).ok()).unwrap_or_default(); self.cursor_key = key;
            let mut p = POINT::default(); let _ = GetCursorPos(&mut p); if WindowFromPoint(p) == self.hwnd { let _ = ScreenToClient(self.hwnd, &mut p); if p.y as f32 >= self.top() && p.x as f32 >= self.left() { SetCursor(Some(c.0)); } }
            if custom && old != c.0 { let _ = DestroyIcon(HICON(old.0)); }
        }
        let h = if self.ui { self.g.h as f32 - self.hud.h } else { self.g.h as f32 };
        CUR.with(|q| q.set((c.0, self.top() as i32, self.left() as i32, h as i32)));
    }
    fn erase_px(&self) -> f32 { self.ch.tay * self.s }

    // ---- bố cục ----
    unsafe fn layout(&mut self) -> Result<()> {
        let s = self.s; let h = 54.0 * s; self.btns.clear();
        let mut items: Vec<(Act, &str, f32)> = vec![(Act::Menu, "Bài", 44.0), (Act::Side, "Trang", 48.0), (Act::Undo, "Hoàn tác", -60.0), (Act::Redo, "Làm lại", 56.0)];
        // số âm: khoảng ngăn nhóm phía trước nút
        for i in 0..10 { items.push((Act::Slot(i), "", if i == 0 { -34.0 } else { 34.0 })); }
        items.extend([(Act::Pen, "Viết tay", -58.0), (Act::Tool(Tool::Eraser), "Tẩy", 48.0), (Act::Tool(Tool::To), "Tô màu", 52.0), (Act::Tool(Tool::Select), "Chọn", 52.0), (Act::Tool(Tool::Space), "Chèn dòng", 66.0), (Act::Tool(Tool::Shape), "Hình", -52.0), (Act::Tool(Tool::Solid), "Hình khối", 60.0), (Act::Tool(Tool::Plot), "Đồ thị", 52.0), (Act::Tool(Tool::Oxy), "Oxy", 46.0), (Act::Tool(Tool::Oxyz), "Oxyz", 48.0), (Act::Tool(Tool::Stat), "Thống kê", 60.0), (Act::Tool(Tool::Lab), "Hóa", 44.0), (Act::Tool(Tool::Ly), "Lý", 42.0), (Act::Tool(Tool::Gear), "Dụng cụ", 58.0), (Act::Tool(Tool::Teach), "Dạy", 48.0), (Act::Image, "Ảnh, PDF", 58.0), (Act::Tool(Tool::Laser), "Laser", -52.0), (Act::Sound, "Tiếng", 52.0), (Act::Hide, "Ẩn (Tab)", 60.0)]);
        let (mut x, mut y) = (8.0 * s, 4.0 * s); let maxw = self.g.w as f32 - 8.0 * s; self.seps.clear();
        // thiếu chút ít bề rộng thì co nút lại cho vừa một hàng
        let k = ((maxw - x - 1.0) / items.iter().map(|i| (i.2.abs() + if i.2 < 0.0 { 17.0 } else { 0.0 }) * s).sum::<f32>()).min(1.0); let k = if k < 0.9 { 1.0 } else { k }; let gap = 17.0 * s * k;
        for (a, l, w) in items {
            let new = w < 0.0; let w = w.abs() * s * k;
            if x + w + if new { gap } else { 0.0 } > maxw { x = 8.0 * s; y += h + 2.0 * s; }
            else if new { self.seps.push([x + gap / 2.0, y + 9.0 * s, y + h - 9.0 * s]); x += gap; }
            self.btns.push(Btn { r: [x, y, x + w, y + h], a, label: l.to_string() }); x += w;
        }
        self.bar = self.g.panel(self.g.w as f32, y + h + 5.0 * s)?; self.hud = self.g.panel(self.g.w as f32, 26.0 * s)?;
        self.side = if self.side_on { Some(self.g.panel((150.0 * s).floor(), (self.g.h as f32 - self.bar.h - self.hud.h).max(8.0))?) } else { None };
        self.open_strip()
    }
    /// Hàng nút phụ của chế độ đang chọn.
    unsafe fn open_strip(&mut self) -> Result<()> {
        // đang ở đầu trang thì vẫn thấy trọn dòng đầu khi hàng nút hiện ra
        let glued = (self.v.oy + self.top()).abs() < 2.0; let s = self.s; self.sbtns.clear(); let mut v: Vec<(Act, String, f32)> = vec![]; let mut add = |a, l: &str, w: f32| v.push((a, l.to_string(), w));
        match self.tool {
            Tool::Eraser => { add(Act::EraseSize(0), "Cả nét", 56.0); add(Act::EraseSize(1), "Từng phần", 68.0); add(Act::CoTay, "", -290.0); }
            Tool::Select => { for (k, l, w) in [(chon::KHUNG, "Chọn", 56.0), (chon::XOAY, "Xoay", 56.0), (chon::KHOI, "Xoay 3D", 60.0), (chon::CAT, "Cắt ảnh", 60.0)] { add(Act::Chon(k), l, w); } if !self.sel.is_empty() { add(Act::SelCopy, "Chép", -56.0); add(Act::SelColor, "Màu bút", 60.0); add(Act::SelDel, "Xóa", 56.0); add(Act::Neat(0), "Căn dòng", -64.0); add(Act::Neat(1), "Thẳng dấu =", 76.0); add(Act::Neat(2), "Thẳng lề", 62.0); add(Act::Neat(3), "Nắn hình", 62.0); } }
            Tool::Shape => { add(Act::Magnet, "Bắt điểm", 60.0); for (i, (t, l)) in SHAPES.iter().enumerate() { add(Act::Shape(*t), l, match i { 16 => -72.0, 17..=19 => 72.0, 1 => -74.0, 2 => 76.0, 4 | 6 | 10 | 20 | 25 | 28 => -60.0, _ => 60.0 }); } add(Act::Line(0), "Theo bút", -56.0); add(Act::Line(1), "Nét đứt", 56.0); add(Act::Line(2), "Mũi tên", 56.0); }
            Tool::Solid => { add(Act::Magnet, "Bắt điểm", 60.0); for (i, (t, l)) in SOLIDS.iter().enumerate() { add(Act::Shape(*t), l, match i { 2 | 7 | 10 | 13 => -60.0, 4 | 5 => 84.0, 6 | 15 | 16 => 76.0, 9 | 14 => 74.0, 17 => 68.0, 18 => 88.0, 19 => 74.0, 20 => -70.0, _ => 60.0 }); } add(Act::Bd(bieudo_ui::TXOAY), "Tròn xoay", -66.0); add(Act::Bd(bieudo_ui::MCAT), "Mặt cắt", 60.0); }
            Tool::Space => { add(Act::Rows(1), "Mỗi câu +1", 74.0); add(Act::Rows(5), "Mỗi câu +5", 74.0); add(Act::Rows(-1), "Mỗi câu -1", 74.0); add(Act::Rows(0), "Bỏ dòng thừa", 84.0); }
            Tool::Plot if self.d.chinh => { add(Act::Truc(0), "Xong", 56.0); add(Act::Truc(1), "Phóng to", -62.0); add(Act::Truc(2), "Thu nhỏ", 60.0); for (k, l) in [(3, "Giãn x"), (4, "Co x"), (5, "Giãn y"), (6, "Co y")] { add(Act::Truc(k), l, if k == 3 { -52.0 } else { 52.0 }); } add(Act::Truc(7), "Khoảng x, y", -80.0); add(Act::Truc(8), "Vừa khung", 72.0); }
            Tool::Plot if self.thpt.lg => self.lg_strip(&mut add),
            Tool::Stat => self.bd_strip(&mut add),
            Tool::Plot => { add(Act::Shape(T::Axes), "Hệ trục", 60.0); add(Act::Shape(T::Half), "Gạch miền", 88.0); add(Act::System, "Nhập hệ BPT", 78.0); add(Act::Mot, "Trục số", 60.0); add(Act::Corners, "Đỉnh miền", -66.0); add(Act::Edge, "Gạch sát biên", 80.0); add(Act::Shape(T::Move), "Di chuyển", -60.0); add(Act::Ham, "Hàm số", -60.0); add(Act::Truc(0), "Chỉnh trục", 70.0); add(Act::Bien, "Bảng biến thiên", 96.0); add(Act::Bd(bieudo_ui::LUONG), "Lượng giác", -70.0); add(Act::Bd(bieudo_ui::DTICH), "Diện tích", 66.0); }
            Tool::To => self.to_strip(&mut add),
            Tool::Lab | Tool::Ly => self.lab_strip(&mut add),
            Tool::Oxy => self.oxy_strip(&mut add),
            Tool::Oxyz => self.xyz_strip(&mut add),
            Tool::Gear => { add(Act::Ruler, "Thước thẳng", 74.0); add(Act::Protractor, "Thước đo góc", 80.0); add(Act::Compass, "Compa", 60.0); add(Act::Magnet, "Bắt điểm", -60.0); }
            Tool::Teach => { add(Act::Mark, "Khoanh đáp án", 90.0); add(Act::Curtain, "Che bảng", 60.0); for m in [1, 3, 5, 10, 15] { add(Act::Timer(m), &format!("{m} phút"), if m == 1 { -56.0 } else { 56.0 }); } add(Act::Hold, "Tự nắn hình", -104.0); add(Act::Line2, "Tự căn dòng", 92.0); }
            _ => {}
        }
        if !v.is_empty() || self.tool == Tool::Laser { v.push((Act::HuongDan, "Hướng dẫn".into(), -66.0)); }
        // bộ chữ để đặt tên điểm nằm ở hàng riêng
        let first = v.len(); if matches!(self.tool, Tool::Shape | Tool::Solid) && self.shape == T::Name || self.tool == Tool::Oxyz && self.xyz.cong == oxyz_ui::TEN { for c in b'A'..=b'Z' { v.push((Act::Letter(c), (c as char).to_string(), 34.0)); } v.push((Act::Prime, "Dấu phẩy '".into(), -70.0)); v.push((Act::Letter(0), "Xóa tên".into(), 60.0)); }
        if v.is_empty() || !self.ui { self.strip = None; } else {
            let h = 50.0 * s; let l = self.side.as_ref().map_or(0.0, |p| p.w); let maxw = self.g.w as f32 - l; let (mut x, mut y) = (6.0 * s, 3.0 * s);
            let k = ((maxw - 12.0 * s) / v[..first].iter().map(|b| b.2.abs() * s + if b.2 < 0.0 { 12.0 * s } else { 0.0 }).sum::<f32>()).min(1.0); let k = if k < 0.82 { 1.0 } else { k };
            for (i, (a, t, w)) in v.into_iter().enumerate() { if i == first && i > 0 { x = 6.0 * s; y += h; } if w < 0.0 { x += 12.0 * s * k; } let w = w.abs() * s * k; if x + w > maxw { x = 6.0 * s; y += h; } self.sbtns.push(Btn { r: [x, y, x + w, y + h], a, label: t }); x += w; }
            self.strip = Some(self.g.panel(maxw, y + h + 3.0 * s)?);
        }
        if glued { self.v.oy = -self.top(); } self.bar_dirty = true; self.hud_dirty = true; self.clamp_view(); Ok(())
    }
    fn thumb_h(&self) -> f32 { (112.0 * self.s * PAGE_H0 / PAGE_W).floor() }
    fn thumb_rect(&self, i: usize) -> [f32; 4] { let s = self.s; let y = (self.bar.h + 12.0 * s + i as f32 * (self.thumb_h() + 14.0 * s) - self.side_y).floor(); let x = (30.0 * s).floor(); [x, y, x + (112.0 * s).floor(), y + self.thumb_h()] }

    unsafe fn draw_ui(&mut self) -> Result<()> {
        let s = self.s; if !self.ui { return Ok(()); }
        if self.bar_dirty {
            let small = self.g.font(11.0 * s, true)?; let big = self.g.font(17.0 * s, true)?;
            let on = |a: Act| match a { Act::Pen => self.tool == Tool::Pen, Act::HuongDan => self.cd.bat, Act::Tool(t) => self.tool == t, Act::Sound => self.snd.as_ref().is_some_and(|q| q.on), Act::Side => self.side_on, Act::EraseSize(z) => self.erase == z, Act::Chon(k) => self.ch.kieu == k, Act::Shape(t) => self.shape == t, Act::Line(l) => self.line == l, Act::Edge => self.edge, Act::Truc(k) => k == 0 && self.d.chinh || k == 7 && self.entry.as_ref().is_some_and(|e| e.kind == Ask::Khung), Act::Letter(c) => self.letter & 0x7f == c, Act::Prime => self.letter & 0x80 != 0, Act::Magnet => self.bat, Act::System => self.entry.as_ref().is_some_and(|e| e.kind == Ask::System), Act::Ruler => self.gear.ruler.is_some(), Act::Protractor => self.gear.pro.is_some(), Act::Compass => self.gear.comp.is_some(), Act::Hold => self.d.giu, Act::Line2 => self.d.tu, Act::Curtain => self.d.che.is_some(), Act::Mark => self.tool == Tool::Teach, Act::Oxy => self.entry.as_ref().is_some_and(|e| e.kind == Ask::Oxy), Act::Ham => self.entry.as_ref().is_some_and(|e| e.kind == Ask::Ham), Act::Bien => self.entry.as_ref().is_some_and(|e| e.kind == Ask::Bien), Act::Mot => self.entry.as_ref().is_some_and(|e| e.kind == Ask::Mot), Act::Xyz(k) => self.xyz_on(k), Act::Bd(k) => self.bd_on(k), Act::To(k) => self.to_on(k), _ => self.lab_on(a) };
            let btn = |p: &Paint, b: &Btn| { if b.a == Act::CoTay { self.tay_ve(p, b, &small); return; } let r = b.r; let cx = (r[0] + r[2]) / 2.0; let on = on(b.a);
                if on { p.round([r[0] + 1.0, r[1], r[2] - 1.0, r[3] - 1.0], 3.0 * s, SEL); }
                if matches!(b.a, Act::Letter(_) | Act::Prime) { p.text(&b.label, if b.label.len() == 1 { &big } else { &small }, [r[0], r[1] + 14.0 * s, r[2], r[3] - 12.0 * s], if on { ACC } else { TXT }); return; }
                icon(p, b.a, cx - 10.0 * s, r[1] + 7.0 * s, s, if on { ACC } else { TXT }); p.text(&b.label, &small, [r[0] - 4.0, r[3] - 21.0 * s, r[2] + 4.0, r[3] - 4.0 * s], if on { ACC } else { SUB }); };
            self.g.draw(&self.bar, |p| {
                p.round([0.0, 0.0, self.bar.w, self.bar.h], 0.0, BAR); p.round([0.0, self.bar.h - 1.0, self.bar.w, self.bar.h], 0.0, LINE);
                for q in &self.seps { p.round([q[0].floor(), q[1], q[0].floor() + 1.0, q[2]], 0.0, LINE); }
                for b in &self.btns {
                    let r = b.r; let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0); let Act::Slot(i) = b.a else { btn(p, b); continue };
                    let q = &self.slots[i as usize]; let rad = (4.5 + 6.5 * ((q.base - SIZE_MIN) / 9.0).clamp(0.0, 1.0).sqrt()) * s; let col = COLORS[mau_so(q.color) as usize];
                    if self.cur == i as usize { p.ring(cx, cy, rad + 3.5 * s, 2.0 * s, if matches!(self.tool, Tool::Pen | Tool::To | Tool::Shape | Tool::Plot | Tool::Oxy | Tool::Solid | Tool::Oxyz | Tool::Stat | Tool::Lab | Tool::Ly | Tool::Gear | Tool::Teach) { ACC } else { [0.6, 0.63, 0.68, 1.0] }); }
                    p.dot(cx, cy, rad, col); p.ring(cx, cy, rad - 0.5, 1.0, [col[0] * 0.62, col[1] * 0.62, col[2] * 0.62, 1.0]);
                    // vạch nhỏ dưới ô bút báo bút này đang ở nét đứt, chấm hay chấm gạch
                    let v: &[(f32, f32)] = match q.dash { 1 => &[(-9.0, -4.0), (-2.5, 2.5), (4.0, 9.0)], 2 => &[(-7.0, -5.5), (-0.7, 0.8), (5.5, 7.0)], 3 => &[(-9.0, -3.0), (-0.7, 0.8), (3.0, 9.0)], _ => &[] }; for (a, b) in v { p.poly(&[[cx + a * s, r[3] - 5.0 * s], [cx + b * s, r[3] - 5.0 * s]], 2.0 * s, TXT); }
                }
            })?;
            if let Some(t) = &self.strip { self.g.draw(t, |p| { p.round([0.0, 0.0, t.w, t.h], 0.0, [0.988, 0.99, 0.994, 1.0]); p.round([0.0, t.h - 1.0, t.w, t.h], 0.0, LINE); for b in &self.sbtns { btn(p, b); } })?; }
            if let Some(t) = &self.side {
                let num = self.g.font(13.0 * s, true)?; let mut add = self.side_add.r;
                self.g.draw(t, |p| {
                    p.round([0.0, 0.0, t.w, t.h], 0.0, [0.94, 0.945, 0.955, 1.0]); p.round([t.w - 1.0, 0.0, t.w, t.h], 0.0, LINE);
                    for i in 0..=self.l.pages.len() {
                        let r = self.thumb_rect(i); let (y0, y1) = (r[1] - self.bar.h, r[3] - self.bar.h); if y1 < -20.0 || y0 > t.h + 20.0 { continue; }
                        if i == self.l.pages.len() { let y1 = y0 + 44.0 * s; add = [r[0], r[1], r[2], r[1] + 44.0 * s]; p.round([r[0], y0, r[2], y1], 2.0 * s, [1.0; 4]); p.frame([r[0] + 0.5, y0 + 0.5, r[2] - 0.5, y1 - 0.5], 1.0, [0.78, 0.8, 0.83, 1.0]); let (cx, cy) = ((r[0] + r[2]) / 2.0, (y0 + y1) / 2.0); p.poly(&[[cx - 7.0 * s, cy], [cx + 7.0 * s, cy]], 1.6 * s, SUB); p.poly(&[[cx, cy - 7.0 * s], [cx, cy + 7.0 * s]], 1.6 * s, SUB); continue; }
                        let cur = i == self.p; if cur { p.round([r[0] - 3.0 * s, y0 - 3.0 * s, r[2] + 3.0 * s, y1 + 3.0 * s], 2.0 * s, ACC); } else { p.round([r[0] - 1.0, y0 - 1.0, r[2] + 1.0, y1 + 1.0], 0.0, [0.7, 0.72, 0.76, 1.0]); }
                        p.text(&format!("{}", i + 1), &num, [0.0, y0, r[0] - 3.0 * s, y0 + 20.0 * s], if cur { ACC } else { SUB });
                    }
                })?;
                self.side_add.r = add;
            }
            self.bar_dirty = false;
        }
        self.cd_ve()?;
        if self.d.dem.is_some() { self.ve_dem()?; }
        if self.hud_dirty {
            let err = self.saver.as_ref().and_then(|v| v.err.lock().ok().and_then(|e| e.clone())); let mut t = String::new();
            let _ = write!(t, "{}     Trang {}/{}     ", self.saver.as_ref().map_or("Bài mới".into(), |v| stem(&v.path)), self.p + 1, self.l.pages.len());
            if let Some(e) = &err { let _ = write!(t, "CHƯA LƯU ĐƯỢC, đang lưu lại: {e}     "); }
            let hint = if !self.note.is_empty() { self.note.clone() } else { match self.tool { Tool::To => self.to_hint(), Tool::Lab | Tool::Ly => self.lab_hint(), Tool::Oxy => self.oxy_hint(), Tool::Oxyz => self.xyz_hint(), Tool::Stat => self.bd_hint(), Tool::Plot if self.thpt.lg => self.bd_hint(), Tool::Plot if self.d.chinh => "Kéo gốc O, cạnh hoặc góc khung để chỉnh. Kéo trong khung: dời hệ trục".into(), Tool::Solid if self.vua.is_some() => "Kéo đỉnh: mở rộng hình. Kéo trong hình: xoay. Kéo chỗ trống: vẽ thêm".into(), Tool::Shape | Tool::Plot | Tool::Solid => hint(self.shape, self.got.len() + self.ch.dau.is_some() as usize).to_string(), Tool::Select => self.chon_hint().into(), Tool::Teach => "Bấm vào đáp án, hoặc kéo khung để khoanh".into(), Tool::Space if !de::parts(&self.b).is_empty() => "Bấm + hoặc - ở cuối câu, hoặc kéo xuống để thêm dòng".into(), Tool::Space => "Kéo xuống: thêm dòng. Kéo lên: bớt dòng".into(),
                Tool::Gear if self.gear.comp.is_some() => "Kéo mũi nhọn: đặt tâm. Kéo chân phấn: chỉnh bán kính. Vẽ trên vòng mờ: quay cung. Xoay núm: cả đường tròn".into(), Tool::Gear => "Kéo thước để di chuyển. Nút tròn: xoay. Vẽ sát mép để kẻ".into(), _ => String::new() } };
            t.push_str(&hint); if !hint.is_empty() { t.push_str("     "); }
            t.push_str(match self.pen_seen { 1 => "Không nhận lực nhấn bút", 2 => "Không nhận lực nhấn bút", _ => "" });
            if self.stats {
                let (ram, ws) = memory(); let (_, vram) = self.g.info(); let per = 1000.0 / self.hz; let _ = write!(t, "     Số nét: {}     Màn: {:.0} Hz", self.b.alive, self.hz);
                if self.gaps.len() > 10 { let _ = write!(t, "     Khung hình: {:.1} ms, 95% dưới {:.1} ms, rớt khung {:.1}%", percentile(&self.gaps, 0.5), percentile(&self.gaps, 0.95), 100.0 * self.gaps.iter().filter(|g| **g > per * 1.5).count() as f32 / self.gaps.len() as f32); }
                if !self.lat.is_empty() { let _ = write!(t, "     Độ trễ bút: {:.1} ms", percentile(&self.lat, 0.5)); }
                let _ = write!(t, "     RAM: {:.0} MB     VRAM: {:.0} MB", if ram > 0.0 { ram } else { ws }, vram as f64 / 1048576.0);
            }
            let f = self.g.font(12.0 * s, false)?; let c = if err.is_some() { [0.75, 0.1, 0.1, 1.0] } else { SUB };
            self.g.draw(&self.hud, |p| { p.round([0.0, 0.0, self.hud.w, self.hud.h], 0.0, BAR); p.round([0.0, 0.0, self.hud.w, 1.0], 0.0, LINE); p.text(&t, &f, [12.0 * s, 5.0 * s, self.hud.w, self.hud.h], c); })?;
            self.hud_dirty = false;
        }
        Ok(())
    }

    // ---- bài và trang ----
    fn title(&self) { let t = self.saver.as_ref().map_or("Bài mới".into(), |v| stem(&v.path)); unsafe { let _ = SetWindowTextW(self.hwnd, &HSTRING::from(format!("{t} - Bảng phấn"))); } }
    /// Đưa mọi thay đổi sang luồng ghi file. Bài mới chỉ có file khi đã có gì để lưu.
    unsafe fn flush(&mut self) {
        if self.bench.is_some() { return; } let p = self.p; std::mem::swap(&mut self.b, &mut self.l.pages[p].1);
        if self.saver.is_none() && self.l.pages.iter().any(|q| !q.1.strokes.is_empty()) {
            let t = windows::Win32::System::SystemInformation::GetLocalTime(); let d = lesson_dir(); let base = self.want.take().unwrap_or_else(|| format!("Bài {:04}-{:02}-{:02} {:02}h{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute));
            let f = (0..).map(|i| d.join(if i == 0 { format!("{base}.bang") } else { format!("{base} ({i}).bang") })).find(|f| !f.exists()).unwrap(); let h = self.l.header();
            match write_all(&f, &h).and_then(|_| Saver::new(f.clone(), h.len() as u64)) { Ok(v) => { self.saver = Some(v); self.l.saved = self.l.images.len(); remember(&f); self.note.clear(); } Err(e) => self.note = format!("CHƯA LƯU ĐƯỢC vào {}: {e}", d.display()) }
            self.hud_dirty = true;
        }
        if let Some(v) = &self.saver {
            let mut o = vec![]; for i in self.l.saved..self.l.images.len() { o.extend(self.l.image_rec(i)); } self.l.saved = self.l.images.len();
            if self.l.order_dirty { o.extend(self.l.page_list()); self.l.order_dirty = false; } for i in 0..self.l.pages.len() { o.extend(self.l.drain(i)); } v.write(o);
        }
        std::mem::swap(&mut self.b, &mut self.l.pages[p].1); if self.saver.is_some() { self.title(); }
    }
    unsafe fn show_page(&mut self) -> Result<()> {
        self.sel.clear(); self.got.clear(); self.ch.dau = None; self.to_thoi(false); self.trace.clear(); self.drag = Drag::None; self.v.page_h = page_height(self.b.bottom); self.glide_y = 0.0; let uid = self.l.pages[self.p].0; self.v.oy = -self.top(); self.g.select(uid)?; self.clamp_view(); self.bar_dirty = true; self.hud_dirty = true; Ok(())
    }
    unsafe fn goto(&mut self, p: usize) -> Result<()> {
        if p == self.p || p >= self.l.pages.len() { return Ok(()); } self.flush(); self.make_thumb()?;
        let q = self.p; std::mem::swap(&mut self.b, &mut self.l.pages[q].1); self.p = p; std::mem::swap(&mut self.b, &mut self.l.pages[p].1);
        self.show_thumb(p);
        self.show_page()
    }
    unsafe fn add_page(&mut self) -> Result<()> { let u = self.l.next_uid; self.l.next_uid += 1; let at = self.p + 1; self.l.pages.insert(at, (u, Board::default())); self.l.order_dirty = true; self.goto(at) }
    unsafe fn del_page(&mut self) -> Result<()> {
        if MessageBoxW(Some(self.hwnd), w!("Xóa trang này? Không hoàn tác được."), w!("Bảng phấn"), MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2) != IDYES { return Ok(()); }
        self.flush(); if self.l.pages.len() == 1 { let u = self.l.next_uid; self.l.next_uid += 1; self.l.pages.push((u, Board::default())); }
        let p = self.p; self.b = Board::default(); let (uid, _) = self.l.pages.remove(p); self.thumbs.remove(&uid); self.g.forget(uid); self.p = p.min(self.l.pages.len() - 1); let p = self.p; std::mem::swap(&mut self.b, &mut self.l.pages[p].1); self.l.order_dirty = true; self.flush(); self.show_page()
    }
    unsafe fn set_lesson(&mut self, l: Lesson, saver: Option<Saver>) -> Result<()> {
        self.close_lesson(); self.want = None; self.l = l; self.saver = saver; self.p = 0; self.b = std::mem::take(&mut self.l.pages[0].1); self.stale.clear(); self.g.forget_all(); self.thumbs.clear(); self.side_y = 0.0; self.g.drop_images(); self.note.clear();
        // ảnh và trang PDF chỉ tải khi sắp nhìn tới, nên bài nặng vẫn mở ngay
        self.bad.clear(); self.thumb_ok.clear(); self.asked.clear(); self.lesson += 1; self.load.want(vec![]);
        self.title(); self.show_page()
    }
    unsafe fn close_lesson(&mut self) { self.flush(); if let Some(mut v) = self.saver.take() { if !v.finish() { fatal(&format!("Chưa lưu xong {}. Kiểm tra ổ đĩa rồi mở lại bài.", stem(&v.path))); } } }
    unsafe fn open(&mut self, f: &Path) -> Result<()> {
        if f.extension().is_some_and(|e| e.eq_ignore_ascii_case("tex")) { return self.open_tex(f); }
        if self.saver.as_ref().is_some_and(|v| v.path == f) { return Ok(()); } self.close_lesson(); let keep = std::mem::take(&mut self.l); self.l = Lesson::default(); self.p = 0; self.b = Board::default(); drop(keep);
        let mut hurt = PathBuf::new(); let r = Lesson::open(f).and_then(|(l, ok, dead)| if dead > 0.4 || l.hurt { if l.hurt { hurt = f.with_extension("hong"); std::fs::copy(f, &hurt)?; } let d = l.full(); write_all(f, &d)?; let (l, ok, _) = Lesson::parse(&d).ok_or(std::io::ErrorKind::InvalidData)?; Ok((l, ok)) } else { Ok((l, ok)) }).and_then(|(l, ok)| Ok((l, Saver::new(f.to_path_buf(), ok as u64)?)));
        match r { Ok((mut l, v)) => { l.saved = l.images.len(); remember(f); self.set_lesson(l, Some(v))?; if hurt.as_os_str().is_empty() { Ok(()) } else { self.message(format!("File bị lỗi một phần. Đã mở phần còn đọc được.\nFile gốc: {}\n\nBấm để đóng.", hurt.display())) } } Err(e) => { self.set_lesson(Lesson::default(), None)?; self.message(format!("Không mở được {}\n{e}\n\nBấm để đóng.", f.display())) } }
    }
    unsafe fn file_dialog(&self, save: bool, filter: &str, start: &str) -> Option<PathBuf> {
        let mut b = [0u16; 1024]; for (d, s) in b.iter_mut().zip(start.encode_utf16()) { *d = s; } let fl: Vec<u16> = filter.encode_utf16().collect(); let dir = HSTRING::from(self.saver.as_ref().and_then(|v| v.path.parent().map(|p| p.to_path_buf())).unwrap_or_else(|| lesson_dir()).as_os_str());
        let mut o = OPENFILENAMEW { lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32, hwndOwner: self.hwnd, lpstrFilter: PCWSTR(fl.as_ptr()), lpstrFile: windows::core::PWSTR(b.as_mut_ptr()), nMaxFile: 1024, lpstrInitialDir: PCWSTR(dir.as_ptr()), lpstrDefExt: if save { if filter.contains("*.pdf") { w!("pdf") } else if filter.contains("*.png") { w!("png") } else { w!("bang") } } else { PCWSTR::null() }, Flags: OFN_EXPLORER | OFN_NOCHANGEDIR | if save { OFN_OVERWRITEPROMPT } else { OFN_FILEMUSTEXIST }, ..Default::default() };
        let ok = if save { GetSaveFileNameW(&mut o) } else { GetOpenFileNameW(&mut o) }; if !ok.as_bool() { return None; } let n = b.iter().position(|c| *c == 0).unwrap_or(0); Some(PathBuf::from(String::from_utf16_lossy(&b[..n])))
    }
    unsafe fn save_as(&mut self) -> Result<()> {
        self.flush(); let Some(old) = self.saver.as_ref().map(|v| v.path.clone()) else { return self.message("Bài trống.\n\nBấm để đóng.".into()) };
        let Some(f) = self.file_dialog(true, "Bài giảng (*.bang)\0*.bang\0\0", &stem(&old)) else { return Ok(()) }; if f == old { return Ok(()); }
        let mut v = self.saver.take().unwrap(); if !v.finish() { return self.message("Chưa lưu được, kiểm tra ổ đĩa.\n\nBấm để đóng.".into()); } drop(v);
        // chép xong mới chuyển sang file mới; lỗi thì viết tiếp vào file cũ
        let r = std::fs::copy(&old, &f).and_then(|_| { let (n, m) = (std::fs::metadata(&old)?.len(), std::fs::metadata(&f)?.len()); if n != m { return Err(std::io::Error::other("chép chưa đủ")); } Saver::new(f.clone(), n) }); let e = r.as_ref().err().map(|e| e.to_string());
        self.saver = match r { Ok(v) => { remember(&f); Some(v) } Err(_) => std::fs::metadata(&old).and_then(|m| Saver::new(old.clone(), m.len())).ok() }; self.title(); self.hud_dirty = true;
        if let Some(e) = e { return self.message(format!("Không lưu được {}\n{e}\n\nBài vẫn ở file cũ. Bấm để đóng.", f.display())); } Ok(())
    }
    unsafe fn make_thumb(&mut self) -> Result<()> { if self.bench.is_none() { let u = self.l.pages[self.p].0; let o = self.thumbs.remove(&u); let t = self.g.thumb(&self.b, (112.0 * self.s).floor(), self.thumb_h(), o)?; self.thumbs.insert(u, t); self.thumb_dirty = false; } Ok(()) }
    unsafe fn menu(&mut self) -> Result<()> {
        let m = CreatePopupMenu()?; let rec = recents(); let mut id = 1; let mut acts = vec![];
        let mut add = |t: &str, a: Option<Act>| { match a { Some(a) => { let _ = AppendMenuW(m, MF_STRING, id, &HSTRING::from(t)); acts.push(a); id += 1; } None => { let _ = AppendMenuW(m, MF_SEPARATOR, 0, None); } } };
        add("Bài mới\tCtrl+N", Some(Act::New)); add("Mở bài...\tCtrl+O", Some(Act::Open)); add("Lưu thành...\tCtrl+S", Some(Act::SaveAs)); add("Xuất PDF nền bảng...\tCtrl+P", Some(Act::Pdf(false))); add("Xuất PDF nền trắng (để in)...", Some(Act::Pdf(true))); add("Xuất trang thành ảnh...", Some(Act::Png)); add("Thư mục bài giảng", Some(Act::Folder)); add("", None);
        add("Mở đề LaTeX (.tex)...\tCtrl+L", Some(Act::Tex)); for (i, t) in ["nhỏ", "vừa", "to"].iter().enumerate() { add(&format!("{}Cỡ chữ đề: {t}", if self.tex.0 == i as u8 { "✓ " } else { "" }), Some(Act::TexSize(i as u8))); } for (i, t) in BLANKS.iter().enumerate() { add(&format!("{}Cách {t} dòng sau mỗi câu", if self.tex.1 == i as u8 { "✓ " } else { "" }), Some(Act::TexBlank(i as u8))); } add("File .tex mẫu", Some(Act::TexSample)); add("", None);
        for (i, f) in rec.iter().enumerate() { add(&stem(f).replace('&', "&&"), Some(Act::Recent(i))); } if !rec.is_empty() { add("", None); }
        add("Thêm trang\tCtrl+M", Some(Act::AddPage)); add("Xóa hết trang", Some(Act::Clear)); add("Xóa trang...", Some(Act::DelPage)); add("", None);
        if self.l.images.iter().any(|i| mopdf::read_entry(i).is_some()) { add(if self.board_pdf { "✓ PDF nền bảng, chữ trắng" } else { "PDF nền bảng, chữ trắng" }, Some(Act::Paper)); add("", None); }
        if self.snd.is_some() { add("Âm lượng, kiểu tiếng phấn...", Some(Act::Sound)); add("", None); }
        let now = face(); let mine = !FACES.iter().any(|f| f.1 == now); let tick = |on: bool, t: &str| format!("{}{t}", if on { "✓ " } else { "" });
        let mut group = |t: &str, v: Vec<(String, Act)>| { if let Ok(q) = CreatePopupMenu() { for (l, a) in v { let _ = AppendMenuW(q, MF_STRING, id, &HSTRING::from(l)); acts.push(a); id += 1; } let _ = AppendMenuW(m, MF_POPUP, q.0 as usize, &HSTRING::from(t)); } };
        let mut v: Vec<(String, Act)> = FACES.iter().enumerate().map(|(i, f)| (tick(f.1 == now, f.0), Act::Face(i as u8))).collect(); v.push((tick(mine, "Màu khác..."), Act::Face(255))); group("Màu bảng", v);
        group("Cỡ con trỏ", ["Nhỏ", "Vừa", "To"].iter().enumerate().map(|(i, t)| (tick(self.tip == i as u8, t), Act::Tip(i as u8))).collect());
        let mut add = |t: &str, a: Option<Act>| { match a { Some(a) => { let _ = AppendMenuW(m, MF_STRING, id, &HSTRING::from(t)); acts.push(a); id += 1; } None => { let _ = AppendMenuW(m, MF_SEPARATOR, 0, None); } } };
        add(&tick(auto_name(), "Tự đặt tên điểm"), Some(Act::AutoName)); add(&tick(self.cd.bat, "Hướng dẫn khi chọn công cụ"), Some(Act::CdBat)); add("", None);
        add("Toàn màn hình\tF11", Some(Act::Full)); add(if self.stats { "Ẩn thông số máy" } else { "Hiện thông số máy" }, Some(Act::Stats)); add("Đo tốc độ", Some(Act::Bench)); add("Trang thử 5.000 nét", Some(Act::Fill));
        let mut p = POINT { x: 8, y: self.bar.h as i32 }; let _ = ClientToScreen(self.hwnd, &mut p); let r = TrackPopupMenu(m, TPM_RETURNCMD | TPM_LEFTALIGN, p.x, p.y, None, self.hwnd, None).0; let _ = DestroyMenu(m);
        if r > 0 { if let Some(a) = acts.get(r as usize - 1) { return self.act(*a); } } Ok(())
    }

    unsafe fn pick_color(&self) -> Option<[u8; 3]> {
        let mut own = [COLORREF(0xffffff); 16]; let b = face().board; let rgb = COLORREF(b[0] as u32 | (b[1] as u32) << 8 | (b[2] as u32) << 16); own[0] = rgb;
        let mut c = CHOOSECOLORW { lStructSize: std::mem::size_of::<CHOOSECOLORW>() as u32, hwndOwner: self.hwnd, rgbResult: rgb, lpCustColors: own.as_mut_ptr(), Flags: CC_FULLOPEN | CC_RGBINIT, ..Default::default() };
        if !ChooseColorW(&mut c).as_bool() { return None; } let v = c.rgbResult.0; Some([v as u8, (v >> 8) as u8, (v >> 16) as u8])
    }

    // ---- ảnh và bộ nhớ tạm ----
    unsafe fn put_image(&mut self, data: Vec<u8>) -> Result<bool> {
        let id = self.l.images.len() as u32; let Ok((w, h)) = self.g.load_image(id, &data) else { return Ok(false) }; self.l.images.push(std::sync::Arc::new(data));
        let k = (1100.0 / w as f32).min(1500.0 / h as f32).min(1.0); let (w, h) = (w as f32 * k, h as f32 * k); let c = self.world(self.left() + (self.g.w as f32 - self.left()) / 2.0, self.bar.h + 90.0 * self.s); let (x, y) = ((c[0] - w / 2.0).max(140.0), c[1].max(10.0));
        let i = self.b.put(0, IMAGE, &[], Some((id, Rect { x0: x, y0: y, x1: x + w, y1: y + h }))); self.b.push_op(Op { on: vec![i], ..Default::default() }); let r = self.b.strokes[i as usize].bbox; self.redraw(&[r]);
        self.tool = Tool::Select; self.ch.kieu = chon::KHUNG; self.sel = vec![i]; self.open_strip()?; Ok(true)
    }
    unsafe fn clip_text(&self) -> String { if OpenClipboard(Some(self.hwnd)).is_err() { return String::new(); } let t = GetClipboardData(13).ok().map(|h| { let g = HGLOBAL(h.0); let p = GlobalLock(g) as *const u16; if p.is_null() { return String::new(); } let n = GlobalSize(g) / 2; let v = std::slice::from_raw_parts(p, n); let e = v.iter().position(|c| *c == 0).unwrap_or(n); let t = String::from_utf16_lossy(&v[..e]); let _ = GlobalUnlock(g); t }).unwrap_or_default(); let _ = CloseClipboard(); t }
    unsafe fn paste(&mut self) -> Result<()> {
        if !self.clip.is_empty() && GetClipboardSequenceNumber() == self.clip_seq {
            // chép dán trong app: đặt lệch xuống một chút, vẫn trong tầm nhìn
            let mut bb = Rect::EMPTY; for c in &self.clip { bb.join(&c.3); } let t = self.world(self.left(), self.top()); let y = if bb.y0 + 40.0 > t[1] && bb.y0 < t[1] + (self.g.h as f32 - self.top()) / self.v.zoom - 60.0 { 40.0 } else { t[1] + 60.0 - bb.y0 };
            let (mut on, mut r) = (vec![], vec![]); let x = Xf { k: 1.0, d: [40.0, y] }; for (c, k, im, b, v) in self.clip.clone() { let v: Vec<Seg> = v.iter().map(|g| Seg { a: x.at(g.a), b: x.at(g.b), ..*g }).collect(); let (p, q) = (x.at([b.x0, b.y0]), x.at([b.x1, b.y1])); let i = self.b.put(c, k, &v, if im == NONE { None } else { Some((im, Rect { x0: p[0], y0: p[1], x1: q[0], y1: q[1] })) }); on.push(i); r.push(self.b.strokes[i as usize].bbox); }
            self.b.push_op(Op { on: on.clone(), ..Default::default() }); self.redraw(&r); self.tool = Tool::Select; self.ch.kieu = chon::KHUNG; self.sel = on; return self.open_strip();
        }
        if OpenClipboard(Some(self.hwnd)).is_err() { return Ok(()); }
        let grab = |f: u32| -> Option<Vec<u8>> { let h = GetClipboardData(f).ok()?; let g = HGLOBAL(h.0); let p = GlobalLock(g) as *const u8; if p.is_null() { return None; } let v = std::slice::from_raw_parts(p, GlobalSize(g)).to_vec(); let _ = GlobalUnlock(g); Some(v) };
        let mut data = grab(RegisterClipboardFormatW(w!("PNG"))); let mut files = vec![];
        if data.is_none() { if let Some(d) = grab(8) { if d.len() > 40 {
            // DIB thiếu phần đầu file: ghép lại thành BMP cho bộ giải mã
            let u = |i: usize| u32::from_le_bytes(d[i..i + 4].try_into().unwrap()); let bits = u16::from_le_bytes([d[14], d[15]]); let pal = if bits <= 8 { let n = u(32); (if n == 0 { 1 << bits } else { n }) * 4 } else if u(16) == 3 && u(0) == 40 { 12 } else { 0 };
            let mut o = b"BM".to_vec(); o.extend((d.len() as u32 + 14).to_le_bytes()); o.extend([0; 4]); o.extend((14 + u(0) + pal).to_le_bytes()); o.extend(&d); data = Some(o);
        } } }
        let text = if data.is_none() { grab(13).map(|d| { let v: Vec<u16> = d.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|c| *c != 0).collect(); String::from_utf16_lossy(&v) }) } else { None };
        if data.is_none() { if let Ok(h) = GetClipboardData(15) { let d = HDROP(h.0); for i in 0..DragQueryFileW(d, u32::MAX, None) { let mut b = [0u16; 1024]; let k = DragQueryFileW(d, i, Some(&mut b)); files.push(PathBuf::from(String::from_utf16_lossy(&b[..k as usize]))); } } }
        let _ = CloseClipboard(); if !files.is_empty() { return self.drop_files(files); } if let Some(t) = text { return self.paste_text(&t); }
        let ok = match data { Some(d) => { let d = if d.starts_with(b"BM") { self.g.to_png(&d).unwrap_or(d) } else { d }; self.put_image(d)? } None => false };
        if !ok { self.note = "Chưa có ảnh hoặc chữ để dán".into(); self.hud_dirty = true; self.dirty = true; } Ok(())
    }
    /// Mở PDF: mỗi trang thành một trang bảng để viết lên.
    unsafe fn open_pdf(&mut self, f: PathBuf) -> Result<()> {
        let d = match std::fs::read(&f) { Ok(d) => std::sync::Arc::new(d), Err(e) => return self.message(format!("Không đọc được {}\n{e}\n\nBấm để đóng.", f.display())) };
        let n = match mopdf::Doc::open(d) { Ok(d) => d.sizes.len(), Err(e) => return self.message(format!("Không mở được {}\n{e}.\n\nBấm để đóng.", f.file_name().unwrap_or_default().to_string_lossy())) };
        let name = stem(&f); self.pdf = Some((f, n)); if n == 1 { self.add_pdf(&[0]).map(|_| ()) } else { self.typed.remove(&Ask::PdfPages); self.ask(Ask::PdfPages, &format!("{name}: {n} trang. Chọn trang"), "Ví dụ: 1-3, 7. Để trống: tất cả", "") }
    }
    unsafe fn add_pdf(&mut self, pages: &[usize]) -> Result<Option<String>> {
        let Some((f, _)) = self.pdf.clone() else { return Ok(None) }; let Ok(raw) = std::fs::read(&f) else { return Ok(Some("Không tìm thấy file PDF".into())) }; let e = std::sync::Arc::new(mopdf::doc_entry(&raw)); drop(raw);
        // cùng một file mở lần nữa thì dùng lại bản đã có trong bài
        let doc = match self.l.images.iter().position(|i| i.len() == e.len() && **i == *e) { Some(i) => i, None => { self.l.images.push(e.clone()); self.l.images.len() - 1 } };
        let sizes = match mopdf::open_entry(&self.l.images[doc]) { Ok(d) => d.sizes, Err(e) => return Ok(Some(e)) }; self.flush();
        // trang đang mở còn trống thì PDF chiếm luôn trang đó
        let blank = self.b.alive == 0; let at = if blank { self.p } else { self.p + 1 };
        for (k, &n) in pages.iter().enumerate() {
            let Some(s) = sizes.get(n) else { continue }; let id = self.l.images.len() as u32; self.l.images.push(std::sync::Arc::new(mopdf::page_entry(doc as u32, n as u32)));
            let r = Rect { x0: 0.0, y0: 0.0, x1: PAGE_W, y1: PAGE_W * s[1] / s[0] }; if k == 0 && blank { self.b.put(0, NEN, &[], Some((id, r))); continue; }
            let mut b = Board::default(); b.put(0, NEN, &[], Some((id, r))); let u = self.l.next_uid; self.l.next_uid += 1; self.l.pages.insert(at + k, (u, b)); self.l.order_dirty = true;
        }
        self.pdf = None; self.set_tool(Tool::Pen)?; if blank { self.g.drop_tiles(); self.thumb_dirty = true; self.show_page()?; } else { self.goto(at)?; } self.flush(); self.note = format!("Đã thêm {} trang PDF", pages.len()); self.hud_dirty = true; self.dirty = true; Ok(None)
    }
    /// Xử lý chữ vừa gõ xong. Trả về lời nhắc nếu gõ chưa đúng.
    pub unsafe fn answer(&mut self, k: Ask, t: &str) -> Result<Option<String>> {
        match k {
            Ask::PdfPages => { let n = self.pdf.as_ref().map_or(0, |p| p.1); match mopdf::ranges(t, n) { Some(v) => self.add_pdf(&v), None => Ok(Some(format!("Nhập trang từ 1 đến {n}, ví dụ 1-3, 7"))) } }
            Ask::HoaPt | Ask::HuuCo | Ask::DongPhan | Ask::PhanUng => self.lab_answer(k, t), Ask::Ly => self.ly_answer(t), Ask::Oxy => self.oxy_ve(t), Ask::Ham => self.ham_ve(t), Ask::Bien => self.bang_ve(t), Ask::Khung => self.khung_dat(t), Ask::Mot => self.mot_ve(t), Ask::Xyz => self.xyz_answer(t), Ask::Goc | Ask::DienTich | Ask::TronXoay | Ask::Cot | Ask::NhomSo | Ask::Hop | Ask::Cay | Ask::Ven => self.bd_answer(k, t),
            Ask::System => {
                let v = match bpt::parse(t) { Ok(v) => v, Err(e) => return Ok(Some(e)) }; let mode = self.edge as u8; let pen = self.pen();
                // hệ trục vừa đặt mà còn trống thì vẽ vào đó; không thì tìm chỗ trống trên bảng cho hệ mới
                let empty = self.axes_seen().filter(|&a| !self.b.geo.n.iter().any(|n| n.k == K::Half && n.vis && n.i[0] == a)); let mut g = (*self.b.geo).clone();
                if empty.is_some() { bpt::draw(&mut g, &v, empty, [0.0; 2], mode, pen); } else {
                    let (a, b) = (self.world(self.left(), self.top()), self.world(self.g.w as f32, self.g.h as f32 - self.hud.h)); let (w, h) = (b[0].min(PAGE_W) - a[0].max(0.0), b[1] - a[1]); let x0 = a[0].max(0.0); let size = { let mut t = Geo::default(); let ax = bpt::draw(&mut t, &v, None, [1500.0, 1500.0], mode, pen); let f = t.frame(ax, &t.eval()); [f[2] - f[0], f[3] - f[1]] };
                    let free = |c: P| { let r = Rect { x0: c[0] - size[0] / 2.0 - 40.0, y0: c[1] - size[1] / 2.0 - 30.0, x1: c[0] + size[0] / 2.0 + 40.0, y1: c[1] + size[1] / 2.0 + 30.0 }; let mut o = vec![]; self.b.query(&r, &mut o); r.x0 > 60.0 && r.x1 < PAGE_W - 60.0 && r.y0 > a[1] - 1.0 && r.y1 < b[1] + 1.0 && o.iter().all(|&i| self.b.strokes[i as usize].kind == NEN) };
                    let mut spot = None; for fy in [0.5, 0.42, 0.58, 0.35, 0.65] { for fx in [0.5, 0.7, 0.3, 0.8, 0.2, 0.62, 0.38] { let c = [x0 + w * fx, a[1] + h * fy]; if spot.is_none() && free(c) { spot = Some(c); } } }
                    let c = spot.unwrap_or_else(|| [PAGE_W / 2.0, self.b.strokes.iter().filter(|s| s.alive && s.kind != NEN).map(|s| s.bbox.y1).fold(0.0, f32::max) + 90.0 + size[1] / 2.0]); bpt::draw(&mut g, &v, None, c, mode, pen); if spot.is_none() { self.glide_y = (c[1] - size[1] / 2.0 - 60.0) * self.v.zoom - self.v.oy - self.top(); }
                }
                self.geo_commit(g); self.typed.remove(&k); self.shape = T::Half; self.flush(); self.thumb_dirty = true; self.last_edit = qpc(); self.bar_dirty = true; self.entry = None; Ok(None)
            }
        }
    }
    /// Báo cho luồng tải biết những ảnh đang cần, gần chỗ nhìn nhất đứng trước.
    fn need_images(&mut self) {
        if self.bench.is_some() || self.l.images.is_empty() { return; }
        let z = self.v.zoom; let wide = if z > 1.35 { 3600 } else if z > 0.62 { 2500 } else { 1500 }; let mut v: Vec<(u32, u32, bool)> = vec![]; let n = self.l.pages.len();
        let of = |i: usize| if i == self.p { &self.b } else { &self.l.pages[i].1 }; let imgs = |b: &Board| -> Vec<u32> { b.strokes.iter().filter(|s| s.img != NONE && s.alive).map(|s| s.img).collect() };
        for i in [Some(self.p), Some(self.p + 1), self.p.checked_sub(1)].into_iter().flatten().filter(|i| *i < n) { for id in imgs(of(i)) { v.push((id, wide, false)); } }
        if self.ui && self.side_on { for i in 0..n { let r = self.thumb_rect(i); if r[3] > 0.0 && r[1] < self.g.h as f32 && !(self.thumbs.contains_key(&self.l.pages[i].0) && self.thumb_ok.contains(&self.l.pages[i].0)) { for id in imgs(of(i)) { if self.g.has_image(id).is_none() { v.push((id | SMALL, 280, true)); } } } } }
        let mut jobs = vec![]; let mut key = vec![];
        for (id, w, small) in v {
            let k = id & !SMALL; if self.bad.contains(&k) || key.iter().any(|q: &(u32, u32)| q.0 == id) { continue; } let Some(d) = self.l.images.get(k as usize) else { continue }; let e = mopdf::read_entry(d);
            if let Some(h) = self.g.has_image(id) { if small || e.is_none() || h + 40 >= w { continue; } }
            key.push((id, w)); jobs.push(Job { id, w, data: d.clone(), doc: e.and_then(|e| self.l.images.get(e.0 as usize).cloned()), board: self.board_pdf, lesson: self.lesson });
        }
        if key != self.asked { self.asked = key; self.load.want(jobs); }
    }
    unsafe fn loaded(&mut self) {
        while let Ok(d) = self.load.rx.try_recv() {
            if d.lesson != self.lesson || d.board != self.board_pdf { continue; } let k = d.id & !SMALL; self.asked.retain(|a| a.0 != d.id); self.dirty = true;
            let ok = match &d.px { Some((w, h, px)) => self.g.put_pixels(d.id, *w, *h, px).is_ok(), None => false };
            if !ok { self.bad.push(k); self.note = "Có ảnh hoặc trang PDF bị lỗi".into(); self.hud_dirty = true; continue; }
            // ảnh thu nhỏ dựng lúc chưa có ảnh thì dựng lại
            for i in 0..self.l.pages.len() { let b = if i == self.p { &self.b } else { &self.l.pages[i].1 }; let u = self.l.pages[i].0; if b.strokes.iter().any(|s| s.img == k && s.alive) && !self.thumb_ok.contains(&u) { self.stale.push(u); self.thumb_ok.push(u); } }
        }
    }
    // ---- đề LaTeX, xuất file ----
    fn save_tex(&self) { let _ = std::fs::write(conf().with_file_name("BangPhan-de.txt"), format!("{} {}", self.tex.0, self.tex.1)); }
    fn tex_style(&self) -> de::Style { let q = self.pen(); de::Style::of((q.color, q.base, q.feel), [44.0, 54.0, 70.0][self.tex.0.min(2) as usize], BLANKS[self.tex.1.min(3) as usize]) }
    /// Dàn mã LaTeX; ảnh tìm cạnh file .tex, nạp vào `imgs` với số thứ tự từ `first`.
    unsafe fn lay_tex(&mut self, src: &str, dir: Option<&Path>, first: u32) -> (tex::Doc, de::Report, Vec<Vec<u8>>) {
        // file con gọi bằng \input nằm cạnh file chính
        let src = match dir { Some(dir) => tex::inputs(src, &mut |f| { let p = dir.join(f.replace('/', "\\")); let mut q = p.clone().into_os_string(); q.push(".tex"); [PathBuf::from(q), p].into_iter().find(|p| p.is_file()).and_then(|p| std::fs::read(p).ok()).map(|d| de::decode(&d)) }), None => src.to_string() };
        let d = tex::parse(&src); let st = self.tex_style(); let mut imgs: Vec<Vec<u8>> = vec![]; let g = &self.g;
        let r = de::write(&d, &st, &mut |f| { let dir = dir?; let f = f.replace('/', "\\"); let name = Path::new(&f); let mut c = vec![]; for sub in ["", "images", "img", "hinh", "figures", "fig"] { for e in ["", ".png", ".jpg", ".jpeg", ".PNG", ".JPG", ".bmp"] { let mut p = dir.join(sub).join(name).into_os_string(); p.push(e); c.push(PathBuf::from(p)); } }
            for p in c { if !p.is_file() { continue; } let Ok(d) = std::fs::read(&p) else { continue }; let id = first + imgs.len() as u32; if let Ok((d, w, h)) = g.figure(d) { imgs.push(d); return Some((id, w as f32, h as f32)); } } None });
        (d, r, imgs)
    }
    unsafe fn open_tex(&mut self, f: &Path) -> Result<()> {
        let src = match std::fs::read(f) { Ok(d) => de::decode(&d), Err(e) => return self.message(format!("Không đọc được {}\n{e}\n\nBấm để đóng.", f.display())) };
        let (d, r, imgs) = self.lay_tex(&src, f.parent(), 0); if r.pages.iter().all(|b| b.strokes.is_empty()) { return self.message("File .tex không có nội dung.\n\nBấm để đóng.".into()); }
        let note = de::summary(&d, &r); let mut l = Lesson { images: imgs.into_iter().map(std::sync::Arc::new).collect(), ..Default::default() }; l.pages = r.pages.into_iter().enumerate().map(|(i, b)| (i as u32, b)).collect(); l.next_uid = l.pages.len() as u32; l.order_dirty = true;
        self.set_lesson(l, None)?; self.want = Some(stem(f)); self.flush(); self.stale = self.l.pages.iter().skip(1).map(|p| p.0).collect(); self.thumb_dirty = true; self.last_edit = qpc(); self.set_tool(Tool::Space)?; self.v.oy = -self.top(); self.clamp_view(); self.note = note; self.hud_dirty = true; self.dirty = true; Ok(())
    }
    /// Dán mã LaTeX hoặc chữ thường: chép tiếp xuống dưới phần đang có trên trang.
    unsafe fn paste_text(&mut self, t: &str) -> Result<()> {
        if t.trim().is_empty() || t.len() > 400_000 { return Ok(()); } let first = self.l.images.len() as u32; let (d, r, _) = self.lay_tex(t, None, first); let q = de::append(&mut self.b, &r); self.redraw(&q); self.note = de::summary(&d, &r); self.thumb_dirty = true; self.last_edit = qpc(); self.flush();
        if let Some(y) = q.iter().filter(|r| r.x0 > 0.0).map(|r| r.y0).reduce(f32::min) { self.v.oy = (y - 60.0) * self.v.zoom - self.top(); self.clamp_view(); } self.hud_dirty = true; Ok(())
    }
    unsafe fn tex_sample(&mut self) -> Result<()> {
        let f = lesson_dir().join("de-mau.tex"); if !f.exists() { if let Err(e) = std::fs::write(&f, include_str!("../de-mau.tex")) { return self.message(format!("Không tạo được file mẫu\n{e}\n\nBấm để đóng.")); } }
        let d = HSTRING::from(format!("/select,\"{}\"", f.display())); ShellExecuteW(Some(self.hwnd), w!("open"), w!("explorer.exe"), &d, None, SW_SHOWNORMAL); self.note = format!("File mẫu: {}", f.display()); Ok(())
    }
    /// Nút thêm bớt dòng của một câu: (việc, khung trên màn hình).
    fn row_btns(&self, p: &de::Part, oy: f32) -> [(i32, [f32; 4]); 4] {
        let s = self.s; let h = 32.0 * s; let y = p.y1 * self.v.zoom - oy; let right = ((PAGE_W - 135.0) * self.v.zoom - self.v.ox).min(self.g.w as f32 - 12.0 * s); [(-1, 0.0), (1, 1.0), (5, 2.0), (0, 3.0)].map(|(k, i)| { let x = right - (4.0 - i) * 44.0 * s; (k, [x, y - h - 3.0 * s, x + 40.0 * s, y - 3.0 * s]) })
    }
    fn row_hit(&self, x: f32, y: f32) -> Option<(i32, de::Part)> { de::parts(&self.b).into_iter().rev().find_map(|p| self.row_btns(&p, self.v.oy).iter().find(|(_, r)| x >= r[0] && x <= r[2] && y >= r[1] && y <= r[3]).map(|b| (b.0, p))) }
    /// Thêm bớt dòng cho một câu, hoặc mọi câu trên trang. `k` = 0 là bỏ hết dòng thừa.
    unsafe fn rows(&mut self, p: Option<de::Part>, k: i32) -> Result<()> {
        let f = move |n: i32| if k == 0 { n.min(1) } else { n + k }; let r = match p { Some(p) => { let n = f(p.blank()) - p.blank(); de::add_rows(&mut self.b, p, n) } None => de::set_rows(&mut self.b, f) };
        self.note = if r.is_empty() && de::parts(&self.b).is_empty() { "Trang này không có câu hỏi. Kéo trên bảng để thêm dòng".into() } else if r.is_empty() && k <= 0 { "Không có dòng thừa".into() } else { String::new() };
        self.redraw(&r); self.v.page_h = page_height(self.b.bottom); self.g.drop_tiles(); self.clamp_view(); self.thumb_dirty = true; self.last_edit = qpc(); self.flush(); self.hud_dirty = true; Ok(())
    }
    /// Dựng PDF ở luồng riêng để vẫn viết được trong lúc chờ.
    unsafe fn save_pdf(&mut self, white: bool) -> Result<()> {
        if self.exp.is_some() { self.note = "Đang xuất PDF".into(); self.hud_dirty = true; self.dirty = true; return Ok(()); }
        self.flush(); let name = self.saver.as_ref().map_or("Bài".into(), |v| stem(&v.path)); let p = self.p; let v: Vec<Ink> = (0..self.l.pages.len()).map(|i| if i == p { &self.b } else { &self.l.pages[i].1 }).filter(|b| b.alive > 0).map(|b| (b.segs.clone(), b.strokes.clone())).collect(); if v.is_empty() { return self.message("Bài trống.\n\nBấm để đóng.".into()); }
        let Some(mut f) = self.file_dialog(true, "PDF (*.pdf)\0*.pdf\0\0", &name) else { return Ok(()) }; f.set_extension("pdf"); let im = self.l.images.clone(); let (tx, rx) = std::sync::mpsc::channel(); let h = self.hwnd.0 as isize;
        let _ = std::thread::Builder::new().stack_size(16 << 20).spawn(move || { let r = export_pdf(v, &im, white, &f); let _ = tx.send((r, f)); unsafe { let _ = PostMessageW(Some(HWND(h as _)), crate::tai::MSG, WPARAM(0), LPARAM(0)); } });
        self.exp = Some(rx); self.note = "Đang xuất PDF...".into(); self.hud_dirty = true; self.dirty = true; Ok(())
    }
    unsafe fn exported(&mut self) -> Result<()> { use std::sync::mpsc::TryRecvError::*; let Some(rx) = &self.exp else { return Ok(()) }; match rx.try_recv() { Err(Empty) => Ok(()), Err(Disconnected) => { self.exp = None; self.message("Không xuất được PDF.\n\nBấm để đóng.".into()) } Ok((r, f)) => { self.exp = None; self.saved_as(r, &f) } } }
    unsafe fn save_png(&mut self) -> Result<()> {
        let name = format!("{} trang {}", self.saver.as_ref().map_or("Bài".into(), |v| stem(&v.path)), self.p + 1); let Some(mut f) = self.file_dialog(true, "Ảnh PNG (*.png)\0*.png\0\0", &name) else { return Ok(()) }; f.set_extension("png");
        // ảnh và trang PDF tải theo tầm nhìn, nên phải nạp đủ trước khi chụp cả trang
        let ids: Vec<u32> = self.b.strokes.iter().filter(|s| s.alive && s.img != NONE).map(|s| s.img).collect(); for id in ids { let Some(d) = self.l.images.get(id as usize).cloned() else { continue }; match mopdf::read_entry(&d) {
            Some((doc, n)) => if self.g.has_image(id).is_none_or(|w| w < 2400) { if let Some((w, h, px)) = self.l.images.get(doc as usize).and_then(|d| mopdf::open_entry(d).ok()).and_then(|d| d.page(n as usize, 2500, self.board_pdf)) { let _ = self.g.put_pixels(id, w, h, &px); } }
            None => if self.g.has_image(id).is_none() { let _ = self.g.load_image(id, &d); } } }
        let r = self.g.page_png(&self.b, page_height(self.b.bottom)); match r { Ok(d) => self.saved_as(std::fs::write(&f, d), &f), Err(e) => self.message(format!("Không xuất được ảnh: {}\n\nBấm để đóng.", e.message())) }
    }
    unsafe fn saved_as(&mut self, r: std::io::Result<()>, f: &Path) -> Result<()> { match r { Ok(()) => { self.note = format!("Đã lưu {}", f.display()); self.hud_dirty = true; self.dirty = true; Ok(()) } Err(e) => self.message(format!("Không lưu được {}\n{e}\n\nNếu file đang mở, đóng lại rồi lưu. Bấm để đóng.", f.display())) } }

    unsafe fn drop_files(&mut self, v: Vec<PathBuf>) -> Result<()> {
        for f in v { if f.extension().is_some_and(|e| e.eq_ignore_ascii_case("bang")) { return self.open(&f); } if f.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf")) { self.flush(); return self.open_pdf(f); } if f.extension().is_some_and(|e| e.eq_ignore_ascii_case("tex")) { return self.open_tex(&f); } let ok = match std::fs::read(&f) { Ok(d) => self.put_image(d)?, Err(_) => false }; if !ok { self.note = format!("Không đọc được ảnh {}", f.display()); self.hud_dirty = true; self.dirty = true; } }
        self.flush(); Ok(())
    }

    // ---- lệnh ----
    fn redraw(&mut self, r: &[Rect]) { for q in r { self.g.invalidate(q, self.v.zoom); } self.grow(); self.dirty = true; self.hud_dirty = true; }
    /// Ghi nhận hình sống mới, chỉ dựng lại phần đổi.
    fn geo_commit(&mut self, g: Geo) { self.geo_commit_op(g, Op::default()) }
    fn geo_commit_op(&mut self, g: Geo, op: Op) {
        let old = self.b.geo.clone(); let mut d = vec![false; g.n.len()];
        for (i, n) in g.n.iter().enumerate() { match old.n.get(i) { Some(o) => if o.name != n.name || o.pen != n.pen || o.f != n.f || o.i != n.i || o.line != n.line { d[i] = true; }, None => if n.k == K::Seg { d[n.i[0] as usize] = true; d[n.i[1] as usize] = true; } } }
        g.spread(&old, &mut d);
        // hình vừa dựng cũng có tiếng phấn của chính cây bút đang chọn
        if let Some(s) = &self.snd { let pos = g.eval(); let mut v = vec![]; for i in old.n.len()..g.n.len() { if g.n[i].vis { g.build(i as u32, &pos, &mut v); } } let mm = v.iter().map(|q| dist(q.a, q.b)).sum::<f32>() * bangphan::sound::MM; if mm > 1.0 { s.send(Cmd::Auto(self.pen().feel.kind, mm)); } }
        let r = self.b.set_geo(g, &d, op); self.redraw(&r);
    }
    unsafe fn set_tool(&mut self, t: Tool) -> Result<()> { if self.lab.pop { self.pop = None; } self.d.chinh = false; self.thpt.lg = false; if t == Tool::Plot && !matches!(self.shape, T::Axes | T::Half) { self.shape = if self.axes_seen().is_some() { T::Half } else { T::Axes }; } if t == Tool::Oxy && !self.shape.oxy() { self.shape = if self.axes_seen().is_some() { T::OVec } else { T::Axes }; } if t == Tool::Shape && (matches!(self.shape, T::Axes | T::Half) || self.shape.oxy() || self.shape.solid() || matches!(self.shape, T::Spin | T::Cut | T::Drop | T::Flip | T::Plane)) { self.shape = T::Seg; } if t == Tool::Solid && !SOLIDS.iter().any(|q| q.0 == self.shape) || t == Tool::Solid && matches!(self.shape, T::Seg | T::Line | T::Flip) { self.shape = if self.b.geo.has_space() { T::Spin } else { T::Pyr4 }; } self.sel.clear(); self.got.clear(); self.ch.dau = None; self.ch.kieu = chon::KHUNG; self.to_thoi(false); self.note.clear(); self.vua = None; self.tool = t; self.open_strip() }
    unsafe fn act(&mut self, a: Act) -> Result<()> {
        self.note.clear(); self.bao_cat(); if !matches!(a, Act::Slot(_) | Act::Color(_) | Act::Kind(_) | Act::Dash(_) | Act::Dir | Act::SizeBar | Act::FadeBar | Act::ThickBar | Act::Hide | Act::Line(_) | Act::Magnet) { self.ch.dau = None; self.to_thoi(matches!(a, Act::Undo | Act::Redo)); } if !matches!(a, Act::SelDel | Act::SelCopy | Act::SelColor | Act::Neat(_) | Act::Color(_) | Act::Hide | Act::Slot(_) | Act::Chon(chon::KHUNG | chon::XOAY)) && !self.sel.is_empty() { self.sel.clear(); self.open_strip()?; }
        match a {
            Act::Pen => self.set_tool(Tool::Pen)?,
            // chạm ô đang dùng lần nữa thì mở bảng chọn bút. Trong chế độ hình, đổi ô chỉ đổi phấn, không thoát chế độ
            Act::Slot(i) => { let same = self.cur == i as usize; self.cur = i as usize; if matches!(self.tool, Tool::Pen | Tool::To | Tool::Shape | Tool::Plot | Tool::Oxy | Tool::Solid | Tool::Oxyz | Tool::Stat | Tool::Lab | Tool::Ly | Tool::Gear | Tool::Teach) { if same && self.ui { self.open_pop()?; } } else if self.sel.is_empty() { self.set_tool(Tool::Pen)?; } self.cursor(); }
            Act::Kind(k) => { self.slots[self.cur].feel.kind = k; save_slots(&self.slots); }
            Act::Dash(k) => { self.slots[self.cur].dash = k; save_slots(&self.slots); }
            Act::Color(c) => { let q = &mut self.slots[self.cur]; q.color = tron(c, muc(q.color)); save_slots(&self.slots); self.cursor(); }
            Act::Dir => { let f = &mut self.slots[self.cur].feel; f.direction = !f.direction; save_slots(&self.slots); }
            Act::SizeBar | Act::FadeBar | Act::ThickBar => {}
            // công cụ đang dùng thì giữ nguyên, chỉ nút Viết tay, phím I và Esc mới về bút
            Act::Tool(t) => { if self.tool == t { self.d.chinh = false; self.thpt.lg = false; self.got.clear(); self.open_strip()?; self.cursor(); } else { if t == Tool::Gear && self.gear.ruler.is_none() && self.gear.pro.is_none() && self.gear.comp.is_none() { self.gear.ruler = Some((self.middle(), 0.0)); } self.set_tool(t)?; if matches!(t, Tool::Lab | Tool::Ly) { self.lab_vao(t)?; } if t == Tool::Oxyz { self.xyz_vao()?; } } }
            Act::EraseSize(z) => { self.erase = z; self.tay_luu(); } Act::CoTay => {}
            Act::Chon(k) => { self.ch.kieu = k; self.cursor(); self.open_strip()?; }
            Act::Shape(t) => { self.vua = None; let row = (self.shape == T::Name) != (t == T::Name); self.shape = t; self.got.clear(); self.cursor(); if row { self.open_strip()?; } }
            Act::Line(l) => self.line = l,
            Act::Letter(c) => self.letter = if c == 0 { 0 } else { c | self.letter & 0x80 }, Act::Prime => if self.letter & 0x7f != 0 { self.letter ^= 0x80; },
            Act::KieuGo(v) => { self.kieu_go(v); return Ok(()); }
            Act::LabCho(d) => { lewis::dat_noi_doi(d); let _ = std::fs::write(cho_conf(), if d { "noi doi" } else { "mui ten" }); if let Some(e) = &mut self.entry { e.dirty = true; } self.dirty = true; return Ok(()); }
            Act::HuongDan => self.cd_nut(), Act::CdBat => self.cd_doi(),
            Act::Magnet => { self.bat = !self.bat; self.hits.clear(); let _ = std::fs::write(bat_conf(), if self.bat { "bat" } else { "tat" }); self.note = if self.bat { "Bắt điểm: bật" } else { "Bắt điểm: tắt" }.into(); }
            Act::AutoName => { set_auto_name(!auto_name()); let _ = std::fs::write(name_conf(), if auto_name() { "co" } else { "khong" }); }
            Act::Tip(k) => { self.tip = k; let _ = std::fs::write(tip_conf(), k.to_string()); self.cursor(); }
            Act::Face(k) => { let f = match FACES.get(k as usize) { Some(f) => f.1, None => match self.pick_color() { Some(c) => face_of(c), None => return Ok(()) } }; set_face(f); let _ = std::fs::write(face_conf(), f.board.map(|v| v.to_string()).join(" ")); self.g.forget_all(); self.thumbs.clear(); self.hud_dirty = true; if self.tool == Tool::Lab { self.open_strip()?; } }
            Act::Ruler => self.gear.ruler = if self.gear.ruler.is_some() { None } else { Some((self.middle(), 0.0)) },
            Act::Protractor => self.gear.pro = if self.gear.pro.is_some() { None } else { Some((plus(self.middle(), [-420.0, -110.0]), 0.0)) },
            Act::Compass => self.gear.comp = if self.gear.comp.is_some() { None } else { Some((plus(self.middle(), [240.0, -120.0]), 220.0, 0.0)) },
            Act::SelDel => { let v = std::mem::take(&mut self.sel); let r = self.b.delete(&v); self.redraw(&r); self.open_strip()?; }
            Act::SelCopy => {
                self.clip = self.sel.iter().map(|&i| { let q = &self.b.strokes[i as usize]; (q.color, q.kind, q.img, q.bbox, self.b.segs[q.first as usize..(q.first + q.count) as usize].to_vec()) }).collect(); self.clip_seq = GetClipboardSequenceNumber(); self.note = "Đã chép".into();
            }
            Act::SelColor => { let v = std::mem::take(&mut self.sel); let c = self.slots[self.cur].color; let (n, r) = self.b.transform(&v, Xf { k: 1.0, d: [0.0; 2] }, false, Some(c)); self.sel = n; self.redraw(&r); }
            Act::Undo | Act::Redo => { self.got.clear(); let r = if a == Act::Undo { self.b.undo() } else { self.b.redo() }; self.redraw(&r); }
            Act::Image => { if let Some(f) = self.file_dialog(false, "Ảnh hoặc PDF\0*.pdf;*.png;*.jpg;*.jpeg;*.bmp;*.gif;*.tif;*.tiff\0\0", "") { self.drop_files(vec![f])?; } }
            Act::Side => { self.side_on = !self.side_on; let y = self.v.oy / self.v.zoom; self.layout()?; self.fit(); self.v.oy = y * self.v.zoom; self.clamp_view(); }
            Act::Menu => return self.menu(),
            Act::Page(p) => self.goto(p)?, Act::AddPage => self.add_page()?, Act::DelPage => self.del_page()?,
            Act::New => self.set_lesson(Lesson::default(), None)?,
            Act::Open => if let Some(f) = self.file_dialog(false, "Bài giảng (*.bang)\0*.bang\0\0", "") { self.open(&f)?; },
            Act::Recent(i) => if let Some(f) = recents().get(i) { self.open(f)?; },
            Act::SaveAs => self.save_as()?,
            Act::Tex => if let Some(f) = self.file_dialog(false, "Đề LaTeX (*.tex)\0*.tex;*.txt\0\0", "") { self.open_tex(&f)?; },
            Act::TexSample => self.tex_sample()?, Act::TexSize(k) => { self.tex.0 = k; self.save_tex(); } Act::TexBlank(k) => { self.tex.1 = k; self.save_tex(); }
            Act::Rows(k) => return self.rows(None, k), Act::Pdf(w) => self.save_pdf(w)?, Act::Png => self.save_png()?,
            Act::Folder => { let d = HSTRING::from(self.saver.as_ref().and_then(|v| v.path.parent().map(|p| p.to_path_buf())).unwrap_or_else(|| lesson_dir()).as_os_str()); ShellExecuteW(Some(self.hwnd), w!("open"), &d, None, None, SW_SHOWNORMAL); }
            Act::Clear => { let v: Vec<u32> = (0..self.b.strokes.len() as u32).filter(|&i| self.b.strokes[i as usize].alive && self.b.strokes[i as usize].kind != NEN).collect(); let r = self.b.delete(&v); self.redraw(&r); }
            Act::Fill => { self.add_page()?; fill(&mut self.b, 5000, 65.0, SLOTS[1].feel); self.grow(); self.g.reload(&self.b.segs)?; }
            Act::Sound => return self.tieng_mo(), Act::VolBar => {}
            Act::Mute | Act::Voice(_) => { if let Some(q) = &mut self.snd { match a { Act::Voice(v) => { q.style = v; q.on = true; } _ => { q.send(Cmd::Lift); q.on = !q.on; } } } self.tieng_luu(); self.pop_dirty = true; }
            Act::Stats => self.stats = !self.stats, Act::Full => toggle_full(self.hwnd),
            Act::Hide => { self.ui = !self.ui; self.pop = None; self.open_strip()?; }
            Act::Bench => self.bench_start()?,
            Act::Type(c) => { self.tu_het(); return self.type_char(c); } Act::EntryEnd(ok) => return self.entry_end(ok),
            Act::Oxy => return self.oxy_ask(),
            Act::System => return self.ask(Ask::System, "Hệ bất phương trình (mỗi dòng một bất phương trình)", "Phím: / phân số, <= dấu ≤, → ra khỏi phân số. Ctrl+Enter: vẽ", ""),
            Act::Corners => match self.axes_seen() { Some(a) => { let mut g = (*self.b.geo).clone(); let c = corners(&mut g, a, self.pen()); if c.is_empty() { self.note = "Miền nghiệm không có đỉnh trong khung".into(); } else { self.geo_commit(g); } } None => self.note = "Chưa có hệ trục".into() },
            Act::Edge => { self.edge = !self.edge; if let Some(a) = self.axes_seen() { let mut g = (*self.b.geo).clone(); let m = self.edge as u8 as f32; let v: Vec<usize> = (0..g.n.len()).filter(|&i| g.n[i].k == K::Hatch && g.n[i].vis && g.axes_of(i as u32) == a && g.n[i].f[1] != m).collect(); if !v.is_empty() { for i in v { g.n[i].f[1] = m; } self.geo_commit(g); } } }
            Act::Neat(_) | Act::Hold | Act::Line2 | Act::Curtain | Act::Mark | Act::Timer(_) | Act::Ham | Act::Mot | Act::Bien | Act::Truc(_) => self.act_day(a)?,
            Act::Xyz(k) => { self.xyz_act(k)?; if self.entry.is_some() { return Ok(()); } } Act::XyzBai(i) => return self.xyz_bai(i), Act::Bd(k) => { self.bd_act(k)?; if self.entry.is_some() { return Ok(()); } }
            Act::Lab(_) | Act::LabPick(_) | Act::LabKieu(_) | Act::LabVong | Act::LabLong | Act::LabGo(_) | Act::LabNt(_) | Act::LabHuu(_) => { self.lab_act(a)?; if self.entry.is_some() { return Ok(()); } }
            Act::To(k) => self.to_act(k)?,
            Act::LyLam(k) => if self.ly_act(k)? { return Ok(()); },
            Act::Paper => { self.board_pdf = !self.board_pdf; let _ = std::fs::write(pdf_conf(), if self.board_pdf { "bang" } else { "giay" }); self.asked.clear(); self.bad.clear(); self.thumb_ok.clear(); for i in 0..self.l.images.len() { if mopdf::read_entry(&self.l.images[i]).is_some() { self.g.drop_image(i as u32); self.g.drop_image(i as u32 | SMALL); } } self.g.forget_all(); self.thumbs.clear(); }
        }
        self.gaps.clear(); self.lat.clear(); self.last_present = 0; self.thumb_dirty = true; self.last_edit = qpc(); self.flush();
        self.bar_dirty = true; self.hud_dirty = true; self.pop_dirty = true; self.dirty = true; Ok(())
    }
    /// Hệ trục đang nằm trong tầm nhìn, vẽ sau cùng.
    fn axes_seen(&self) -> Option<u32> { let g = &self.b.geo; let pos = g.eval(); let (a, b) = (self.world(self.left(), self.top()), self.world(self.g.w as f32, self.g.h as f32)); (0..g.n.len() as u32).rev().find(|&i| g.n[i as usize].k == K::Axes && g.n[i as usize].vis && { let f = g.frame(i, &pos); f[2] > a[0] && f[0] < b[0] && f[3] > a[1] && f[1] < b[1] }) }
    /// Đỉnh hoặc vành của khối ngay dưới bút, kéo để đổi cỡ.
    fn tay_khoi(&self, pos: &[P], w: P) -> Option<u32> { let g = &self.b.geo; if !g.has_space() { return None; } let b = g.space().base; (0..g.n.len()).filter(|&i| { let n = &g.n[i]; n.vis && (matches!(n.k, K::P3 | K::OnSeg | K::OnCirc | K::Rim) || n.k == K::Sum && n.line == bangphan::khong_gian::TOP) && b[i] != NONE && !(n.k == K::P3 && n.i[2] != 0 && g.n.iter().any(|q| q.k == K::Round && q.i[0] == n.i[0] && q.i[1] == 2)) }).map(|i| (dist(pos[i], w), i as u32)).filter(|d| d.0 < self.px(18.0)).min_by(|a, b| a.0.total_cmp(&b.0)).map(|d| d.1).or_else(|| g.vanh_tai(pos, w, self.px(12.0))) }
    /// Hai đầu của hình đang kéo. Kéo ngắn (ký hiệu vuông góc, vạch bằng nhau...) thì chỉ bắt điểm khi trúng sát, không hút đầu nét đi chỗ khác.
    fn ngam(&self, pos: &[P], w0: P, now: P) -> (Snap, Snap) { let l = dist(w0, now) * self.v.zoom / self.s; let k = (l * 0.2).clamp(4.0, 16.0); (self.aim(pos, w0, self.px(k)), self.aim(pos, now, self.px(k))) }
    fn aim(&self, pos: &[P], p: P, rad: f32) -> Snap { let g = &self.b.geo; match self.shape { t if t.oxy() => bangphan::oxy::bat(g, pos, p, self.px(18.0)).unwrap_or(Snap::New(K::Free, [0; 4], p)), T::Half => g.grid_snap(pos, p).unwrap_or(Snap::New(K::Free, [0; 4], p)), T::Axes => Snap::New(K::Free, [0; 4], p), t if t.solid() => Snap::New(K::Free, [0; 4], p), _ if !self.bat => Snap::New(K::Free, [0; 4], p), _ => g.snap(pos, p, rad) } }
    /// Nhấc bút trong chế độ đồ thị: kéo dài là kẻ, chạm là gạch bỏ một phía.
    fn plot_up(&mut self, pos: &[P], a: Snap, b: Snap, pa: P, now: P) {
        let mut g = (*self.b.geo).clone(); let pen = self.pen(); let short = dist(pa, now) < self.px(if self.shape == T::Half { 26.0 } else { 60.0 });
        if self.shape == T::Axes { let f = |p: P| Snap::New(K::Free, [0; 4], p); if short { make(&mut g, T::Axes, f([now[0] - 385.0, now[1] - 330.0]), f([now[0] + 385.0, now[1] + 330.0]), 0, pen); } else { make(&mut g, T::Axes, a, b, 0, pen); } self.shape = if self.tool == Tool::Oxy { T::OVec } else { T::Half }; self.bar_dirty = true; self.cursor_key.0 = 255; return self.geo_commit(g); }
        let Some(ax) = g.axes_at(pos, now) else { self.note = "Vẽ hệ trục trước, rồi kẻ đường thẳng trong khung".into(); return };
        if !short { let n = g.n.len(); make(&mut g, T::Half, a, b, self.geo_line(), pen); if g.n.len() > n { self.geo_commit(g); } return; }
        if let Some(h) = g.half_at(pos, now, self.px(9.0)) { let n = &mut g.n[h as usize]; n.line = (n.line == 0) as u8; return self.geo_commit(g); }
        match g.half_at(pos, now, 1e9) { Some(h) => { let s = g.side_of(h, now, pos); strike(&mut g, h, s, self.edge as u8, pen); self.geo_commit(g); } None => self.note = "Chưa có đường thẳng. Kéo qua hai điểm để kẻ".into() } let _ = ax;
    }
    /// Bắt đầu ghi vết của các điểm đang theo dõi.
    fn trails(&self, g: &Geo) -> Vec<(u32, Vec<P>)> { let pos = g.eval(); self.trace.iter().filter(|&&i| g.n.get(i as usize).is_some_and(|n| n.vis)).map(|&i| (i, vec![pos[i as usize]])).filter(|t| t.1[0][0].is_finite()).collect() }
    fn leave(g: &Geo, trail: &mut [(u32, Vec<P>)]) { if trail.is_empty() { return; } let pos = g.eval(); for (i, v) in trail { let q = pos[*i as usize]; if q[0].is_finite() && v.last().is_none_or(|l| dist(*l, q) > 1.5) { v.push(q); } } }
    unsafe fn locus_tap(&mut self, pos: &[P], w: P) -> Result<()> {
        let g = self.b.geo.clone(); let Snap::At(id) = g.snap(pos, w, self.px(26.0)) else { self.note = "Chưa trúng điểm nào".into(); return Ok(()) };
        match self.shape {
            T::Name => { if g.n[id as usize].name != self.letter { let mut t = (*g).clone(); t.n[id as usize].name = self.letter; self.geo_commit(t); } let c = self.letter & 0x7f; if c != 0 { self.letter = self.letter & 0x80 | if c == b'Z' { b'A' } else { c + 1 }; } }
            T::Trace => { if let Some(k) = self.trace.iter().position(|t| *t == id) { self.trace.remove(k); } else { self.trace.push(id); self.shape = T::Move; self.note = "Di chuyển hình để vẽ vết của điểm".into(); } }
            T::Locus => match g.driver(id) {
                Some(d) => { let mut t = (*g).clone(); let l = t.push(K::Locus, [d, id, 0, 0], [0.0; 2], self.pen()); t.n[l as usize].line = self.geo_line(); self.geo_commit(t); }
                None => { if !self.trace.contains(&id) { self.trace.push(id); } self.shape = T::Move; self.note = "Hình chưa có điểm chuyển động. Di chuyển hình để vẽ vết".into(); }
            },
            _ => {
                let d = if matches!(g.n[id as usize].k, K::OnSeg | K::OnCirc | K::Rim) { Some(id) } else { g.driver(id) };
                let Some(d) = d else { self.note = "Chọn điểm nằm trên đoạn thẳng hoặc đường tròn".into(); return Ok(()) };
                let dirty = g.affected(&[d]); let g0 = (*g).clone(); for (k, n) in g0.n.iter().enumerate() { if dirty[k] && n.item != NONE { let r = self.b.hide(n.item); self.g.invalidate(&r, self.v.zoom); } }
                self.run_id = d; self.run_hold = true; self.drag = Drag::Geo { trail: self.trails(&g0), run: Some(qpc()), g: g0.clone(), g0, id: d, whole: false, from: w, dirty, moved: true };
            }
        }
        self.bar_dirty = true; self.cursor(); Ok(())
    }
    /// Điểm tự chạy: đi tới lui trên đoạn, đi vòng trên đường tròn, đều tay chừng 7 giây một lượt.
    fn run_step(&mut self) {
        let now = qpc(); let f = self.freq; if let Drag::Geo { g, id, run: Some(t), trail, .. } = &mut self.drag {
            let dt = (((now - *t) as f64 / f) as f32).min(0.05); *t = now; if bangphan::ly::chay(g, *id, dt) { self.hud_dirty = true; return; } let circ = g.n[*id as usize].k.ring(); let n = &mut g.n[*id as usize].f;
            if circ { n[0] += dt * std::f32::consts::TAU / 7.0; } else { if n[1] == 0.0 { n[1] = 1.0; } n[0] += dt * n[1] / 4.0; if n[0] >= 1.0 { n[0] = 1.0; n[1] = -1.0; } if n[0] <= 0.0 { n[0] = 0.0; n[1] = 1.0; } }
            Self::leave(g, trail); if let Some(v) = trail.iter_mut().find(|v| v.1.len() > 6000) { v.1.drain(..3000); }
        }
    }
    fn middle(&self) -> P { self.world(self.left() + (self.g.w as f32 - self.left()) * 0.5, self.g.h as f32 * 0.55) }

    // ---- bút ----
    /// Chạm vào dụng cụ: trả về việc cần làm, hoặc mép để nét bám theo.
    fn gear_hit(&self, p: P) -> (Option<Drag>, Option<Edge>) {
        let d = |a: P| dist(a, p); let base = self.pen().base;
        if let Some((c, r, a)) = self.gear.comp {
            if d(knob(c, r, a)) < self.px(24.0) { let q = self.pen(); let s = plus(c, turn([r, 0.0], a)); return (Some(Drag::Arc { b: Builder::new(q.base, q.feel, Pt { x: s[0], y: s[1], p: 0.5 }).dashed(self.slots[self.cur].dash), s: vec![], last: (p[1] - c[1]).atan2(p[0] - c[0]), a }), None); }
            if d(c) < self.px(20.0) { return (Some(Drag::NeedleMove(p, c)), None); } if d(grip(c, r, a)) < self.px(20.0) { return (Some(Drag::LegMove(d(c) - r)), None); }
            // ấn bút xuống bất kỳ chỗ nào trên vòng: vạch cung từ đúng chỗ đó, nhấc bút là hết cung
            if self.tool == Tool::Gear && (d(c) - r).abs() < self.px(16.0) { let q = self.pen(); let a = (p[1] - c[1]).atan2(p[0] - c[0]); let s = plus(c, turn([r, 0.0], a)); return (Some(Drag::Arc { b: Builder::new(q.base, q.feel, Pt { x: s[0], y: s[1], p: 0.5 }).dashed(self.slots[self.cur].dash), s: vec![], last: a, a }), None); }
        }
        if let Some((c, a)) = self.gear.pro {
            if d(plus(c, turn([0.0, -PRO_R - 26.0], a))) < self.px(24.0) { return (Some(Drag::ProTurn), None); } let q = turn(minus(p, c), -a);
            if q[1] <= 0.0 && q[0].hypot(q[1]) < PRO_R { return (Some(Drag::ProMove(p, c)), None); }
            if q[1] > 0.0 && q[1] < self.px(26.0) && q[0].abs() < PRO_R { let y = base + 1.0; return (None, Some(Edge::Line(plus(c, turn([-PRO_R, y], a)), plus(c, turn([PRO_R, y], a))))); }
        }
        if let Some((c, a)) = self.gear.ruler {
            let q = turn(minus(p, c), -a); let (l, h) = (RULER[0] / 2.0, RULER[1] / 2.0);
            if q[0].abs() < l + self.px(10.0) { if q[1].abs() < h {
                if (q[0].abs() - (l - 40.0)).hypot(q[1]) < self.px(24.0) { return (Some(Drag::RulerTurn(q[0].signum())), None); } if q[0].abs() < l { return (Some(Drag::RulerMove(p, c)), None); }
            } else if q[1].abs() < h + self.px(28.0) { let y = (h + base + 1.0) * q[1].signum(); return (None, Some(Edge::Line(plus(c, turn([-l, y], a)), plus(c, turn([l, y], a))))); } }
        }
        (None, None)
    }
    /// Bút lơ lửng gần vòng tròn: chân phấn xoay theo mà chưa vạch gì.
    fn hover_leg(&mut self, x: f32, y: f32) {
        if x < self.left() || y < self.top() { return; } let p = self.world(x, y); let m = self.px(30.0);
        if let Some(r) = &mut self.gear.comp { let q = minus(p, r.0); if (q[0].hypot(q[1]) - r.1).abs() < m && dist(p, knob(r.0, r.1, r.2)) > m && dist(p, grip(r.0, r.1, r.2)) > m { r.2 = q[1].atan2(q[0]); self.dirty = true; } }
    }
    fn hold(e: &Option<Edge>, p: P) -> P { match e { Some(Edge::Line(a, b)) => { let u = minus(*b, *a); let t = ((p[0] - a[0]) * u[0] + (p[1] - a[1]) * u[1]) / (u[0] * u[0] + u[1] * u[1]); let t = t.clamp(0.0, 1.0); [a[0] + u[0] * t, a[1] + u[1] * t] } None => p } }
    /// Báo cho luồng tiếng phấn: bút đang ở đâu, chạy nhanh chậm ra sao.
    fn hear(&mut self, q: P, i: &In, touch: Option<u8>) {
        let x = i.x / self.g.w as f32; let Some(s) = &self.snd else { return };
        match touch { Some(k) => s.send(Cmd::Touch(k, i.p, x, self.slots[self.cur].base)), None => { let dt = ((i.t - self.heard.1) as f64 / self.freq) as f32; if dt < 0.0015 { return; } s.send(Cmd::Move(dist(q, self.heard.0) * bangphan::sound::MM / dt, i.p, x)); } }
        self.heard = (q, i.t);
    }
    unsafe fn down(&mut self, i: In) -> Result<()> {
        if self.bench.is_some() { return Ok(()); }
        self.pen_seen = if !i.pen { 1.max(self.pen_seen) } else if !i.pressure { 2 } else { 3 };
        if self.msg.is_some() { self.msg = None; self.dirty = true; return Ok(()); }
        if let Some(e) = &self.entry {
            let (px, py) = self.entry_pos(); let (x, y) = (i.x - px, i.y - py); if x >= 0.0 && y >= 0.0 && x <= e.p.w && y <= e.p.h { return match e.keys.iter().find(|b| x >= b.r[0] && x < b.r[2] && y >= b.r[1] && y < b.r[3]).map(|b| b.a) { Some(a) => self.act(a), None => { self.entry_tap(x, y); Ok(()) } }; }
            // chạm ra ngoài thì cất ô đi, chữ đang gõ vẫn được giữ cho lần sau
            return self.entry_end(false);
        }
        if let Some(p) = &self.pop {
            let (px, py) = self.pop_pos(); let (x, y) = (i.x - px, i.y - py);
            if x >= 0.0 && y >= 0.0 && x <= p.w && y <= p.h {
                let Some(a) = self.pbtns.iter().find(|b| x >= b.r[0] && x < b.r[2] && y >= b.r[1] && y < b.r[3]).map(|b| b.a) else { return Ok(()) };
                if matches!(a, Act::SizeBar | Act::FadeBar | Act::ThickBar | Act::VolBar) { self.drag = Drag::Slider(a); self.slide(a, i.x); return Ok(()); } return self.act(a);
            }
            let tieng = std::mem::take(&mut self.tieng) && !self.lab.pop && !self.xyz.pop; if tieng && self.btns.iter().any(|b| b.a == Act::Sound && i.x >= b.r[0] && i.x <= b.r[2] && i.y >= b.r[1] && i.y <= b.r[3]) { self.pop = None; self.dirty = true; return Ok(()); }
            self.pop = None; self.dirty = true; let lab = std::mem::take(&mut self.lab.pop); self.lab.dong = lab && i.y > self.bar.h && i.y <= self.top(); let xyz = std::mem::take(&mut self.xyz.pop); self.bar_dirty |= xyz; self.xyz.dong = xyz && i.y > self.bar.h && i.y <= self.top();
            // chạm ra bảng chỉ để đóng, không để lại chấm phấn
            if i.y > self.bar.h && !self.lab.dong && !self.xyz.dong || !tieng && self.btns.iter().any(|b| b.a == Act::Slot(self.cur as u8) && i.x >= b.r[0] && i.x <= b.r[2] && i.y >= b.r[1] && i.y <= b.r[3]) { return Ok(()); }
        }
        if self.ui {
            let hit = |v: &[Btn], x: f32, y: f32| v.iter().find(|b| x >= b.r[0] && x <= b.r[2] && y >= b.r[1] && y <= b.r[3]).map(|b| b.a);
            if i.y <= self.bar.h { return match hit(&self.btns, i.x, i.y) { Some(a) => self.act(a), None => Ok(()) }; }
            if i.y >= self.g.h as f32 - self.hud.h { return Ok(()); }
            if i.x < self.left() { self.drag = Drag::Side(i.y, self.side_y); self.hover = Some([i.x, i.y]); return Ok(()); }
            if i.y <= self.top() { return match hit(&self.sbtns, i.x - self.left(), i.y - self.bar.h) { Some(Act::CoTay) => { self.drag = Drag::Slider(Act::CoTay); self.tay_keo(i.x); Ok(()) } Some(a) => self.act(a), None => Ok(()) }; }
        }
        self.bao_cat(); if self.cd_cham(&i) { return Ok(()); } if self.cham_dem(&i) { return Ok(()); } if let Some(o) = self.cham_che(&i) { self.drag = Drag::Che(o); self.dirty = true; return Ok(()); }
        self.glide_y = 0.0; self.glide_f = 0.0; self.glide_t = 0;
        // chạm vào trang bên cạnh đang thấy trên màn thì viết luôn vào trang đó
        for _ in 0..4 { let y = self.world(i.x, i.y)[1]; if y > self.v.page_h + GAP * 0.5 && self.p + 1 < self.l.pages.len() { self.hop(true)?; } else if y < -GAP * 0.5 && self.p > 0 { self.hop(false)?; } else { break; } }
        let w = self.world(i.x, i.y); self.dirty = true; if !self.note.is_empty() { self.note.clear(); self.hud_dirty = true; }
        if i.erase || self.tool == Tool::Eraser { self.drag = Drag::Erase { off: vec![], on: vec![], whole: i.erase || self.erase == 0, at: w }; self.hear(w, &i, Some(5)); return self.moved(i); }
        let mut edge = None;
        if matches!(self.tool, Tool::Pen | Tool::Gear) { let (d, e) = self.gear_hit(w); if let Some(d) = d { if let (Drag::Arc { a, .. }, Some(r)) = (&d, &mut self.gear.comp) { r.2 = *a; } if let Drag::Arc { .. } = d { let k = self.pen().feel.kind; self.hear(w, &i, Some(k)); } self.drag = d; return Ok(()); } edge = e; }
        match self.tool {
            Tool::Pen | Tool::Gear => { let mut q = Self::hold(&edge, w); if edge.is_some() && self.bat { if let Some(k) = dung::near(&self.b, q, self.px(16.0)) { if dist(k, Self::hold(&edge, k)) < 2.0 { q = k; } } } let pen = self.pen(); self.hear(q, &i, Some(pen.feel.kind)); self.yen_moi(q); self.drag = Drag::Ink(Tay::new(pen.base, pen.feel, self.slots[self.cur].dash, 1.0 / self.v.zoom, Pt { x: q[0], y: q[1], p: i.p }), vec![], pen.color, edge); self.newest = i.t; self.last_present = 0; }
            Tool::To => self.to_down(w),
            Tool::Teach => self.drag = Drag::Mark(w, w),
            Tool::Lab | Tool::Ly => self.drag = self.lab_down(w), Tool::Oxyz => return self.xyz_down(w),
            Tool::Laser => { self.laser.push(([f32::NAN; 2], qpc())); self.laser.push((w, qpc())); self.drag = Drag::Laser; }
            Tool::Space => { if let Some((k, q)) = self.row_hit(i.x, i.y) { return self.rows(Some(q), k); } self.drag = Drag::Space(w[1], w[1]); }
            Tool::Select => {
                if self.ch.kieu == chon::KHOI { self.xoay_khoi(w); return Ok(()); } if self.ch.kieu == chon::CAT { self.drag = Drag::Cat(w, w); return Ok(()); } if self.ch.kieu == chon::XOAY && self.xoay_phang(w) { return Ok(()); }
                if !self.sel.is_empty() { let k = self.num_xoay(); if dist(k, w) < self.px(22.0) { let b = self.b.bounds(&self.sel); let c = [(b.x0 + b.x1) / 2.0, (b.y0 + b.y1) / 2.0]; self.lift(); self.drag = Drag::Turn { c, a0: (w[1] - c[1]).atan2(w[0] - c[0]), a: 0.0 }; return Ok(()); } }
                if !self.sel.is_empty() { let b = self.b.bounds(&self.sel); let m = self.px(10.0); if dist([b.x1 + m, b.y1 + m], w) < self.px(24.0) { self.lift(); self.drag = Drag::SelMove { from: w, now: w, scale: true }; return Ok(()); } if w[0] > b.x0 - m && w[0] < b.x1 + m && w[1] > b.y0 - m && w[1] < b.y1 + m { self.lift(); self.drag = Drag::SelMove { from: w, now: w, scale: false }; return Ok(()); } }
                if !self.sel.is_empty() { self.sel.clear(); self.open_strip()?; } self.drag = Drag::Lasso(vec![w]);
            }
            Tool::Plot if self.d.chinh => return self.truc_cham(w), Tool::Plot if self.thpt.lg => self.bd_down(w), Tool::Stat => self.bd_down(w),
            Tool::Oxy => self.oxy_down(w),
            Tool::Shape | Tool::Plot | Tool::Solid => {
                let pos = self.b.geo.eval(); let rad = self.px(18.0);
                // khối vừa vẽ: kéo đỉnh hay vành để đổi cỡ, kéo bên trong để xoay, không phải đổi công cụ
                if let Some(k) = self.vua.filter(|&k| self.shape.solid() && self.b.geo.n.get(k as usize).is_some_and(|n| n.k == K::Base)) { let g = &self.b.geo; let id = self.tay_khoi(&pos, w).filter(|&i| g.space().base[i as usize] == k || g.n[i as usize].i[0] == k).or_else(|| (g.khoi_tai(&pos, w) == Some(k)).then_some(k)); if let Some(id) = id { self.keo_hinh(id, false, w); return Ok(()); } }
                if self.shape == T::Move || self.shape == T::Spin {
                    let g = &self.b.geo; let hit = if self.shape == T::Spin { self.tay_khoi(&pos, w).or_else(|| g.solid_at(&pos, w)).map(|k| (k, false)).or_else(|| bangphan::bieudo::cam(g, &pos, w, self.px(18.0))) } else if let Some(k) = bangphan::bieudo::cam(g, &pos, w, self.px(18.0)).filter(|k| !k.1) { Some(k) } else { match g.snap(&pos, w, self.px(24.0)) { Snap::At(k) => Some((k, false)), _ => g.seg_at(&pos, w, self.px(18.0)).or_else(|| g.circle_at(&pos, w, self.px(18.0))).or_else(|| g.solid_at(&pos, w).filter(|&k| dist(pos[k as usize], w) < self.px(160.0))).map(|k| (k, true)).or_else(|| bangphan::bieudo::cam(g, &pos, w, self.px(18.0))) } };
                    if let Some((id, whole)) = hit { self.keo_hinh(id, whole, w); }
                } else if matches!(self.shape, T::Trace | T::Locus | T::Run | T::Name) { self.locus_tap(&pos, w)?;
                } else if self.shape.drags() { self.drag = Drag::Shape { w0: self.ch.dau.filter(|_| matches!(self.shape, T::Seg | T::Line)).unwrap_or(w), now: w }; }
                else {
                    let mut g = (*self.b.geo).clone(); let pen = self.pen(); let mut got = std::mem::take(&mut self.got); bangphan::khong_gian::loi(); let ok = tap(&mut g, self.shape, w, if self.shape == T::Dot && !self.bat { 0.0 } else { rad }, self.geo_line(), pen, &mut got); self.got = got;
                    if ok { self.geo_commit(g); self.cd_xong(); } else { let l = bangphan::khong_gian::loi(); let t = if l.is_empty() { format!("Chưa trúng. {}", hint(self.shape, self.got.len())) } else { l.into() }; self.bao(&t, w); }
                    self.hud_dirty = true;
                }
            }
            Tool::Eraser => {}
        }
        Ok(())
    }
    /// Nhấc nhóm đang chọn khỏi bảng để kéo; hình sống thì nhấc cả hình.
    fn lift(&mut self) {
        let g = self.b.geo.clone(); let mut roots = vec![]; for &i in &self.sel { if let Some(n) = self.b.node_of(i) { roots.extend(g.roots(n)); } }
        if !roots.is_empty() { let d = g.affected(&roots); for (n, d) in g.n.iter().zip(&d) { if *d && n.vis && n.item != NONE && !self.sel.contains(&n.item) { self.sel.push(n.item); } } }
        // tên điểm viết tay cạnh hình thì nhấc theo hình
        let d = if roots.is_empty() { vec![false; g.n.len()] } else { g.affected(&roots) }; self.ten = bangphan::ten::tim(&self.b, &g, &d, &self.sel); for i in self.ten.iter().flat_map(|t| &t.ids) { if !self.sel.contains(i) { self.sel.push(*i); } }
        for k in 0..self.sel.len() { let r = self.b.hide(self.sel[k]); self.g.invalidate(&r, self.v.zoom); }
    }
    fn unlift(&mut self, ids: &[u32]) { for &i in ids { let r = self.b.show(i); self.g.invalidate(&r, self.v.zoom); } }
    fn sel_xf(&self, from: P, now: P, scale: bool) -> Xf {
        if !scale { return Xf { k: 1.0, d: minus(now, from) }; } let b = self.b.bounds(&self.sel); let (o, e) = ([b.x0, b.y0], [b.x1, b.y1]); let u = minus(e, o); let v = minus(plus(e, minus(now, from)), o);
        let k = ((v[0] * u[0] + v[1] * u[1]) / (u[0] * u[0] + u[1] * u[1]).max(1.0)).clamp(0.1, 10.0); Xf { k, d: [o[0] * (1.0 - k), o[1] * (1.0 - k)] }
    }
    unsafe fn moved(&mut self, i: In) -> Result<()> {
        if let Drag::Slider(a) = self.drag { if a == Act::CoTay { self.tay_keo(i.x); } else { self.slide(a, i.x); } return Ok(()); }
        let w = self.world(i.x, i.y); let z = self.v.zoom; self.dirty = true; let er = self.erase_px() / z; match &self.drag { Drag::Ink(_, _, _, e) => { let q = Self::hold(e, w); self.hear(q, &i, None); } Drag::Arc { .. } | Drag::Erase { .. } => self.hear(w, &i, None), _ => {} } let near = if self.bat { self.px(16.0) } else { 0.0 }; let base = self.pen().base;
        if matches!(self.drag, Drag::Ink(_, _, _, None)) && self.yen_chay(w) { self.newest = i.t; return Ok(()); }
        if let Drag::Truc { .. } = self.drag { self.truc_keo(w); self.newest = i.t; return Ok(()); }
        if let Drag::Che(o) = self.drag { let y = (i.y - o).max(self.top()); self.d.che = Some(self.world(0.0, y)[1]); return Ok(()); }
        if let Drag::Xyz(x, a, _) = self.drag { self.drag = Drag::Xyz(x, a, w); self.newest = i.t; self.hud_dirty = true; return Ok(()); }
        if let Drag::Lab(a, _) = self.drag { self.drag = Drag::Lab(a, if dist(a, w) < self.px(6.0) { a } else { self.lab_dau(a, w) }); self.newest = i.t; return Ok(()); }
        if let Drag::To { .. } = self.drag { self.to_keo(w); self.newest = i.t; return Ok(()); }
        match &mut self.drag {
            Drag::Ink(b, segs, _, e) => { let q = Self::hold(e, w); b.push(Pt { x: q[0], y: q[1], p: i.p }, segs); self.newest = i.t; }
            Drag::Erase { off, on, whole, at } => { *at = w;
                let r = if self.tool == Tool::Eraser { er } else { 12.0 * self.s / z };
                for id in self.b.hit(w[0], w[1], r) { if self.b.strokes[id as usize].kind == TO { continue; } if *whole { let q = self.b.hide(id); self.g.invalidate(&q, z); off.push(id); } else if let Some(v) = self.b.cut(id, w, r) { let q = self.b.hide(id); self.g.invalidate(&q, z); off.push(id); on.extend(v); } }
            }
            Drag::Laser => self.laser.push((w, qpc())), Drag::Space(_, y) => *y = w[1],
            Drag::Mark(_, b) => *b = w, Drag::Turn { c, a0, a } => { let pi = std::f32::consts::PI; let t = (w[1] - c[1]).atan2(w[0] - c[0]) - *a0; *a = detent((t + 3.0 * pi).rem_euclid(2.0 * pi) - pi); self.hud_dirty = true; }
            Drag::Lasso(v) => { let a = v[0]; *v = vec![a, [w[0], a[1]], w, [a[0], w[1]]]; } Drag::Cat(_, b) => *b = w,
            Drag::SelMove { now, .. } => *now = w, Drag::Shape { now, .. } => { *now = w; self.newest = i.t; }
            Drag::Geo { run: Some(_), .. } => {}
            Drag::Geo { g0, g, id, whole, from, moved, trail, .. } => {
                let d = minus(w, *from); if d[0].hypot(d[1]) > 3.0 { *moved = true; } if *whole || g.n[*id as usize].k != K::Lg { *g = g0.clone(); } // góc lượng giác cộng dồn số vòng
                if *whole { for r in g.roots(*id) { let f = &mut g.n[r as usize].f; f[0] += d[0]; f[1] += d[1]; } } else { g.drag(*id, w, d); } self.hud_dirty |= self.tool == Tool::Ly;
                Self::leave(g, trail);
            }
            Drag::RulerMove(a, c) => if let Some(r) = &mut self.gear.ruler { let t = plus(*c, minus(w, *a)); let off = RULER[1] / 2.0 + base + 1.0; self.hits.clear(); match dung::align(&self.b, t, r.1, off, RULER[0] / 2.0, near * 0.8) { Some((c, a, h)) => { r.0 = c; r.1 = a; self.hits = h; } None => r.0 = t } self.hud_dirty = true; }, Drag::ProMove(a, c) => if let Some(r) = &mut self.gear.pro { r.0 = plus(*c, minus(w, *a)); },
            Drag::RulerTurn(side) => if let Some(r) = &mut self.gear.ruler { let mut a = (w[1] - r.0[1]).atan2(w[0] - r.0[0]); let pi = std::f32::consts::PI; while a - r.1 > pi / 2.0 { a -= pi; } while a - r.1 < -pi / 2.0 { a += pi; } 
                // mép đang tựa vào một điểm thì xoay quanh điểm đó, như thước tựa vào đầu phấn
                let off = RULER[1] / 2.0 + base + 1.0; let piv = self.hits.first().copied().filter(|p| { let q = turn(minus(*p, r.0), -r.1); (q[1].abs() - off).abs() < 2.0 && q[0].abs() < RULER[0] / 2.0 }); let old = r.1;
                if let Some(p) = piv { let q = turn(minus(p, r.0), -r.1); let h = minus([*side * (RULER[0] / 2.0 - 40.0), 0.0], q); let d = minus(w, p); a = d[1].atan2(d[0]) - h[1].atan2(h[0]); } r.1 = detent(a);
                if let Some(p) = piv { let q = turn(minus(r.0, p), r.1 - old); r.0 = plus(p, q); self.hits = vec![p]; }
                if let Some((c, a, h)) = dung::align(&self.b, r.0, r.1, off, RULER[0] / 2.0, near * 0.8) { if h.len() > 1 { r.0 = c; r.1 = a; self.hits = h; } } self.hud_dirty = true; },
            Drag::ProTurn => if let Some(r) = &mut self.gear.pro { r.1 = detent((w[1] - r.0[1]).atan2(w[0] - r.0[0]) + std::f32::consts::FRAC_PI_2); },
            Drag::NeedleMove(a, c) => { let t = plus(*c, minus(w, *a)); let k = dung::near(&self.b, t, near); self.hits = k.into_iter().collect(); if let Some(r) = &mut self.gear.comp { r.0 = k.unwrap_or(t); } }
            // mở khẩu độ: đầu phấn bắt được vào giao điểm để lấy đúng độ dài một đoạn
            Drag::LegMove(o) => if let Some(r) = &mut self.gear.comp { let d = minus(w, r.0); let l = (d[0].hypot(d[1]) - *o).max(12.0); let g = grip([0.0; 2], r.1, 0.0); let g = g[1].atan2(g[0]); r.1 = l; r.2 = d[1].atan2(d[0]) - g; let t = plus(r.0, turn([r.1, 0.0], r.2)); let k = dung::near(&self.b, t, near); self.hits = k.into_iter().collect(); if let Some(k) = k { let d = minus(k, r.0); r.1 = d[0].hypot(d[1]).max(12.0); r.2 = d[1].atan2(d[0]); } },
            Drag::Arc { b, s, last, a } => if let Some(r) = &mut self.gear.comp {
                let t = (w[1] - r.0[1]).atan2(w[0] - r.0[0]); let tau = std::f32::consts::TAU; let mut d = (t - *last).rem_euclid(tau); if d > tau / 2.0 { d -= tau; } *last = t; let n = ((d.abs() * r.1) / 5.0).ceil().clamp(1.0, 400.0) as i32;
                for k in 1..=n { let q = plus(r.0, turn([r.1, 0.0], *a + d * k as f32 / n as f32)); b.push(Pt { x: q[0], y: q[1], p: 0.5 }, s); } *a += d; r.2 = *a; self.newest = i.t;
            },
            Drag::Side(y, o) => { self.side_y = (*o + *y - i.y).max(0.0); if (i.y - *y).abs() > 6.0 { self.hover = None; } self.bar_dirty = true; }
            _ => { self.dirty = false; self.dirty |= self.more; }
        }
        Ok(())
    }
    unsafe fn ink_done(&mut self) -> Result<()> {
        if let Drag::Ink(b, mut segs, c, _) = std::mem::replace(&mut self.drag, Drag::None) { segs.extend(b.end()); let k = if self.bench.is_some() { FINE } else { self.pen().feel.kind }; let id = self.b.add(c, k, &segs); self.g.commit(&self.b, id, &self.v)?; if self.bench.is_none() { self.grow(); self.net_xong(id); } }
        Ok(())
    }
    unsafe fn up(&mut self) -> Result<()> {
        if matches!(self.drag, Drag::Ink(..) | Drag::Arc { .. } | Drag::Erase { .. }) { if let Some(s) = &self.snd { s.send(Cmd::Lift); } }
        if !matches!(self.drag, Drag::RulerMove(..) | Drag::RulerTurn(_)) { self.hits.clear(); }
        let ten = std::mem::take(&mut self.ten);
        if let Drag::Ink(..) = self.drag { self.ink_done()?; } else { match std::mem::replace(&mut self.drag, Drag::None) {
            Drag::None => return Ok(()),
            Drag::Erase { off, on, at, .. } => if off.is_empty() { self.to_tay(at) } else { let r = self.b.commit_erase(off, on); self.redraw(&r); } Drag::Slider(Act::VolBar) => self.tieng_luu(), Drag::Slider(Act::CoTay) => self.tay_luu(), Drag::Cat(a, b) => self.cat_anh(a, b)?, Drag::Slider(_) => { save_slots(&self.slots); }
            Drag::To { g, id, item, trong, moved, .. } => self.to_up(g, id, item, trong, moved),
            Drag::Lab(a, b) => self.lab_up(a, b)?, Drag::Xyz(x, a, b) => self.xyz_up(x, a, b)?,
            Drag::Space(a, b) => if (b - a).abs() > 4.0 { let r = self.b.insert_space(a, b - a); self.redraw(&r); self.g.drop_tiles(); },
            Drag::Lasso(v) => { let mut b = Rect::EMPTY; for p in &v { b.join(&Rect { x0: p[0], y0: p[1], x1: p[0], y1: p[1] }); } let small = b.x1 - b.x0 < self.px(8.0) && b.y1 - b.y0 < self.px(8.0); self.sel = if small { self.b.top_at(v[0], self.px(10.0)).into_iter().collect() } else { self.b.inside(&v) }; self.open_strip()?; }
            Drag::SelMove { from, now, scale } => { let x = self.sel_xf(from, now, scale); let ids = std::mem::take(&mut self.sel); self.unlift(&ids); if dist(from, now) > 1.0 { let (n, r) = self.b.transform(&ids, x, false, None); self.sel = n; self.redraw(&r); } else { self.sel = ids; } }
            Drag::Turn { c, a, .. } => { let ids = std::mem::take(&mut self.sel); self.unlift(&ids); if a.abs() > 0.003 { let im = self.anh_xoay(&ids, c, a); let (n, r) = self.b.xoay(&ids, c, a, &ten, &im); self.sel = n; self.redraw(&r); } else { self.sel = ids; } self.open_strip()?; }
            Drag::Truc { g0, g, dirty, moved, .. } => { let ids: Vec<u32> = g0.n.iter().zip(&dirty).filter(|(n, d)| **d && n.item != NONE && n.vis).map(|(n, _)| n.item).collect(); self.unlift(&ids); let mut op = Op::default(); self.ten_ha(&ten, moved.then_some((&g0, &g, &dirty)), &mut op); if moved { let r = self.b.set_geo(g, &dirty, op); self.redraw(&r); } }
            Drag::Mark(a, b) => self.khoanh(a, b)?, Drag::Che(_) => if self.d.che.is_some_and(|y| self.screen([0.0, y])[1] > self.g.h as f32 - self.hud.h - 6.0 * self.s) { self.d.che = None; self.bar_dirty = true; },
            Drag::Shape { w0, now } => {
                let pos = self.b.geo.eval(); let (a, b) = self.ngam(&pos, w0, now); let pa = self.b.geo.snap_pos(&pos, a);
                if self.tool == Tool::Plot || self.shape == T::Axes { self.plot_up(&pos, a, b, pa, now); } else if self.tool == Tool::Oxy { self.oxy_up(a, b, pa, now); }
                else if matches!(self.shape, T::Seg | T::Line) && dist(w0, now) < self.px(if self.ch.dau.is_some() { 12.0 } else { 6.0 }) {
                    // bấm một cái: đây là điểm đầu, chờ chọn điểm thứ hai
                    if self.ch.dau.is_none() { let s = self.aim(&pos, now, self.px(16.0)); self.ch.dau = Some(self.b.geo.snap_pos(&pos, s)); self.ch.tro = self.screen(now); } self.hud_dirty = true;
                }
                else if self.shape == T::Line { let mut g = (*self.b.geo).clone(); if bangphan::geo::duong_thang(&mut g, w0, now, if self.bat { self.px(14.0) } else { 0.0 }, self.geo_line(), self.pen()).is_some() { self.geo_commit(g); } self.ch.dau = None; }
                else if dist(w0, now) < self.px(if self.shape.solid() { 14.0 } else { 6.0 }) {
                    if self.shape.solid() { let mut g = (*self.b.geo).clone(); let f = |p: P| Snap::New(K::Free, [0; 4], p); make(&mut g, self.shape, f([now[0] - 230.0, now[1] - 230.0]), f([now[0] + 230.0, now[1] + 230.0]), 0, self.pen()); self.vua = g.n.iter().rposition(|n| n.k == K::Base).map(|i| i as u32); self.geo_commit(g); self.hud_dirty = true; } else { self.note = format!("{}: kéo dài hơn", hint(self.shape, 0)); } } else { let mut g = (*self.b.geo).clone(); ve_khung(&mut g, self.shape, a, b, self.geo_line(), self.pen()); self.ch.dau = None; if self.shape.solid() { self.vua = g.n.iter().rposition(|n| n.k == K::Base).map(|i| i as u32); } self.geo_commit(g); }
            }
            Drag::Geo { g0, mut g, mut dirty, moved, trail, run, id: vat, whole, from, .. } => {
                if run.is_some() && self.run_hold { self.run_hold = false; self.ten = ten; self.drag = Drag::Geo { g0, g, dirty, moved, trail, run, id: self.run_id, whole: false, from: [0.0; 2] }; return Ok(()); }
                let mut op = Op::default(); let pen = self.pen(); for (_, v) in &trail { let len: f32 = v.windows(2).map(|w| dist(w[0], w[1])).sum(); if len < 6.0 { continue; } let pts: Vec<Pt> = v.iter().map(|q| Pt { x: q[0], y: q[1], p: 0.5 }).collect(); let s = stroke_from(&pts, (pen.base * 0.7).max(1.0), Feel { direction: false, ..pen.feel }); let i = self.b.put(pen.color, pen.feel.kind, &s, None); op.on.push(i); let r = self.b.strokes[i as usize].bbox; self.redraw(&[r]); }
                let ids: Vec<u32> = g0.n.iter().zip(&dirty).filter(|(n, d)| **d && n.item != NONE && n.vis).map(|(n, _)| n.item).collect(); self.unlift(&ids); if moved && !whole && self.tool == Tool::Oxyz { self.xyz_tha(&g0, &mut g, vat, &mut dirty, &mut op); } self.ten_ha(&ten, moved.then_some((&g0, &g, &dirty)), &mut op); if moved { let r = self.b.set_geo(g, &dirty, op); self.redraw(&r); } else if self.tool == Tool::Stat { self.bd_cham(vat, from); } }
            Drag::Arc { b, mut s, .. } => if !s.is_empty() { s.push(b.tail()); let q = self.pen(); let id = self.b.add(q.color, q.feel.kind, &s); self.g.commit(&self.b, id, &self.v)?; self.grow(); },
            Drag::Side(..) => if let Some(h) = self.hover.take() { let a = self.side_add.r; if h[1] >= a[1] && h[1] <= a[3] && h[0] >= a[0] { return self.act(Act::AddPage); } if let Some(p) = (0..self.l.pages.len()).find(|&p| { let r = self.thumb_rect(p); h[1] >= r[1] && h[1] <= r[3] }) { return self.act(Act::Page(p)); } },
            _ => {}
        } }
        self.cd_xong(); if self.bench.is_none() { self.flush(); self.thumb_dirty = true; self.last_edit = qpc(); } self.hud_dirty = true; self.dirty = true; Ok(())
    }
    unsafe fn event(&mut self, e: Ev) -> Result<()> {
        match e {
            Ev::Down(_) if matches!(self.drag, Drag::Geo { run: Some(_), .. }) => { self.run_hold = false; self.up()?; }
            Ev::Down(i) => { if !matches!(self.drag, Drag::None) { self.up()?; } self.down(i)?; self.ten_nhac(); }
            Ev::Hover(x, y) => if matches!(self.drag, Drag::None) { if let Some(s) = &self.snd { s.wake(); } if self.ch.dau.is_some() { self.ch.tro = [x, y]; self.dirty = true; } if self.tool == Tool::Gear && self.bench.is_none() { self.hover_leg(x, y); } },
            Ev::Move(i) => if matches!(self.drag, Drag::None) { } else if self.bench.is_none() { self.moved(i)? },
            Ev::Up => if self.bench.is_none() { self.up()? },
            Ev::MidDown(x, y) => if self.bench.is_none() { self.up()?; self.drag = Drag::Pan(x, y); },
            Ev::MidMove(x, y) => if let Drag::Pan(a, b) = self.drag { self.v.ox += a - x; self.v.oy += b - y; self.drag = Drag::Pan(x, y); self.clamp_view(); },
            Ev::MidUp => if let Drag::Pan(..) = self.drag { self.drag = Drag::None; },
            Ev::Drop(v) => if self.bench.is_none() { self.drop_files(v)?; },
            Ev::Wheel(d, ctrl, x, y) if self.bench.is_none() => {
                if x < self.left() && !ctrl { let max = (self.l.pages.len() as f32 * (self.thumb_h() + 14.0 * self.s) - self.thumb_h()).max(0.0); self.side_y = (self.side_y - d * 120.0 * self.s).clamp(0.0, max); self.bar_dirty = true; self.dirty = true; return Ok(()); }
                if ctrl { let p = self.world(x, y); self.v.zoom = (self.v.zoom * 1.1f32.powf(d)).clamp(0.2, 4.0); self.v.ox = p[0] * self.v.zoom - x; self.v.oy = p[1] * self.v.zoom - y; } else { self.glide_y -= d * 130.0 * self.s; self.dirty = true; return Ok(()); }
                self.clamp_view();
            }
            Ev::Loaded => { self.loaded(); self.exported()?; }
            Ev::Char(c, ms) => if self.entry.is_some() { if c == '\u{16}' && self.entry.as_ref().is_some_and(|e| e.toan.is_some()) { let t = self.clip_text(); self.entry_paste(&t); } else if c == '\u{16}' { for c in self.clip_text().chars().take(300) { let c = if c == '\n' { '↵' } else { c }; if c != '\r' { self.type_char(c)?; } } } else { self.type_key(c, ms)?; } },
            Ev::Key(k, _) if self.entry.is_some() => self.entry_key(k),
            Ev::Key(k, ctrl) => {
                if self.bench.is_some() { if k == VK_ESCAPE.0 { self.bench_end(true)?; } return Ok(()); }
                if !matches!(self.drag, Drag::None) { self.up()?; } let sel = !self.sel.is_empty();
                let a = match (k as u8, ctrl) {
                    (b'Z', true) => Some(Act::Undo), (b'Y', true) => Some(Act::Redo), (b'N', true) => Some(Act::New), (b'O', true) => Some(Act::Open), (b'S', true) => Some(Act::SaveAs), (b'L', true) => Some(Act::Tex), (b'P', true) => Some(Act::Pdf(false)), (b'M', true) => Some(Act::AddPage), (b'C', true) if sel => Some(Act::SelCopy),
                    (b'I', false) => Some(Act::Pen), (b'E', false) => Some(Act::Tool(Tool::Eraser)), (b'V', false) => Some(Act::Tool(Tool::Select)), (b'H', false) => Some(Act::Tool(Tool::Shape)), (b'D', false) => Some(Act::Dash(if self.slots[self.cur].dash == 0 { 1 } else { 0 })), (b'L', false) => Some(Act::Tool(Tool::Laser)), (b'K', false) => Some(Act::Tool(Tool::Lab)), (b'Y', false) => Some(Act::Tool(Tool::Ly)), (0x2E, _) if sel => Some(Act::SelDel),
                    (b'1'..=b'9', false) => Some(Act::Slot(k as u8 - b'1')), (b'0', false) => Some(Act::Slot(9)), (0x09, false) => Some(Act::Hide), _ => None };
                if let Some(a) = a { return self.act(a); }
                match VIRTUAL_KEY(k) {
                    VIRTUAL_KEY(0x56) if ctrl => { self.paste()?; self.flush(); } VIRTUAL_KEY(0x58) if ctrl && sel => { self.act(Act::SelCopy)?; self.act(Act::SelDel)?; }
                    VK_NEXT if ctrl => self.goto(self.p + 1)?, VK_PRIOR if ctrl => if self.p > 0 { self.goto(self.p - 1)?; },
                    VK_NEXT => { self.glide_y += self.g.h as f32 * 0.8; self.dirty = true; } VK_PRIOR => { self.glide_y -= self.g.h as f32 * 0.8; self.dirty = true; }
                    VK_HOME => { self.glide_y = 0.0; self.v.oy = -self.top(); self.clamp_view(); } VK_F11 => toggle_full(self.hwnd),
                    VK_ESCAPE => { self.msg = None; self.pop = None; self.set_tool(Tool::Pen)?; } _ if ctrl && k == b'0' as u16 => self.fit(), _ => {}
                }
                self.dirty = true;
            }
            Ev::Size => {
                let mut r = RECT::default(); GetClientRect(self.hwnd, &mut r)?;
                if r.right > 0 && r.bottom > 0 && (r.right, r.bottom) != (self.g.w, self.g.h) {
                    let glued = (self.v.oy + self.top()).abs() < 2.0; let c = self.v.oy / self.v.zoom; let s = GetDpiForWindow(self.hwnd).max(96) as f32 / 96.0; if s != self.s { self.thumbs.clear(); self.thumb_dirty = true; } self.s = s;
                    self.g.resize(r.right, r.bottom)?; self.pop = None; self.entry = None; self.layout()?; self.fit(); self.v.oy = if glued { -self.top() } else { c * self.v.zoom }; self.clamp_view(); self.hz = refresh(self.hwnd);
                }
            }
            Ev::Paint => self.dirty = true,
            _ => {}
        }
        Ok(())
    }

    /// Bảng chọn bút: loại đầu bút, 30 màu, thanh trượt cỡ nét và thanh đậm.
    unsafe fn open_pop(&mut self) -> Result<()> {
        self.lab.pop = false; self.xyz.pop = false; self.tieng = false;
        let s = self.s; self.pbtns.clear(); let mut add = |a, x: f32, y: f32, w: f32, h: f32| self.pbtns.push(Btn { r: [x * s, y * s, (x + w) * s, (y + h) * s], a, label: String::new() });
        for i in 0..5 { add(Act::Kind(i), 14.0 + 76.0 * i as f32, 14.0, 70.0, 62.0); }
        for i in 0..30 { add(Act::Color(i), 13.0 + 37.6 * (i % 10) as f32, 86.0 + 34.0 * (i / 10) as f32, 37.6, 34.0); }
        add(Act::SizeBar, 14.0, 194.0, 374.0, 46.0); add(Act::FadeBar, 14.0, 242.0, 374.0, 46.0); add(Act::ThickBar, 14.0, 290.0, 374.0, 46.0); add(Act::Dir, 14.0, 340.0, 374.0, 28.0); for i in 0..4 { add(Act::Dash(i), 14.0 + 94.5 * i as f32, 374.0, 90.0, 40.0); }
        self.pop = Some(self.g.panel(402.0 * s, 504.0 * s)?); self.pop_dirty = true; self.dirty = true; Ok(())
    }
    fn pop_pos(&self) -> (f32, f32) {
        if self.lab.pop { return self.lab_pop_pos(); } if self.xyz.pop { return self.xyz_pop_pos(); }
        if self.tieng { let x = self.btns.iter().find(|b| b.a == Act::Sound).map_or(0.0, |b| b.r[0]) - 120.0 * self.s; return (x.min(self.g.w as f32 - 348.0 * self.s).max(6.0).floor(), (self.bar.h + 4.0 * self.s).floor()); }
        let x = self.btns.iter().find(|b| b.a == Act::Slot(self.cur as u8)).map_or(0.0, |b| b.r[0]) - 40.0 * self.s;
        (x.min(self.g.w as f32 - 410.0 * self.s).max(6.0).floor(), (self.bar.h + 4.0 * self.s).floor())
    }
    unsafe fn draw_pop(&mut self) -> Result<()> {
        if self.lab.pop { return self.lab_draw(); } if self.xyz.pop { return self.xyz_draw(); } if self.tieng { return self.tieng_ve(); }
        let Some(pan) = &self.pop else { return Ok(()) }; let s = self.s; let q = self.slots[self.cur];
        let (small, mid) = (self.g.font(11.0 * s, true)?, self.g.font(13.0 * s, false)?);
        self.g.draw(pan, |p| {
            p.round([0.0, 0.0, pan.w, pan.h], 4.0 * s, [0.72, 0.74, 0.77, 1.0]); p.round([1.0, 1.0, pan.w - 1.0, pan.h - 1.0], 3.5 * s, BAR);
            let slider = |r: [f32; 4], name: &str, val: &str, t: f32| {
                p.text(name, &mid, [r[0], r[1] + 2.0 * s, r[2], r[3]], TXT); p.text(val, &mid, [r[2] - 52.0 * s, r[1] + 2.0 * s, r[2], r[3]], SUB);
                let y = r[1] + 33.0 * s; let (a, b) = (r[0] + 8.0 * s, r[2] - 8.0 * s); let x = a + (b - a) * t;
                p.poly(&[[a, y], [b, y]], 3.0 * s, [0.78, 0.8, 0.83, 1.0]); p.poly(&[[a, y], [x, y]], 3.0 * s, ACC); p.dot(x, y, 8.0 * s, ACC); p.dot(x, y, 3.5 * s, [1.0; 4]);
            };
            for b in &self.pbtns { let r = b.r; let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0); match b.a {
                Act::Kind(k) => {
                    let on = q.feel.kind == k; if on { p.round([r[0] - 3.0 * s, r[1] - 3.0 * s, r[2] + 3.0 * s, r[3] + 1.0 * s], 3.0 * s, SEL); }
                    p.round([r[0], r[1], r[2], r[1] + 40.0 * s], 2.0 * s, unit(face().board)); p.text(KINDS[k as usize], &small, [r[0] - 3.0 * s, r[1] + 42.0 * s, r[2] + 3.0 * s, r[3]], if on { ACC } else { TXT });
                }
                Act::Dash(k) => {
                    let on = q.dash == k; p.round(r, 3.0 * s, if on { SEL } else { [0.93, 0.935, 0.945, 1.0] }); let c = if on { ACC } else { TXT }; let (a, e, y) = (r[0] + 10.0 * s, r[2] - 10.0 * s, r[1] + 11.0 * s);
                    let pat: &[(f32, f32)] = match k { 0 => &[(0.0, 1.0)], 1 => &[(0.0, 0.2), (0.4, 0.6), (0.8, 1.0)], 2 => &[(0.0, 0.03), (0.194, 0.224), (0.388, 0.418), (0.582, 0.612), (0.776, 0.806), (0.97, 1.0)], _ => &[(0.0, 0.28), (0.44, 0.47), (0.63, 0.91), (0.97, 1.0)] };
                    for (u, v) in pat { p.poly(&[[a + (e - a) * u, y], [a + (e - a) * v, y]], 2.6 * s, c); } p.text(DASHES[k as usize], &small, [r[0], r[1] + 20.0 * s, r[2], r[3]], c);
                }
                Act::Color(c) => { let col = COLORS[c as usize]; if mau_so(q.color) == c { p.ring(cx, cy, 14.0 * s, 2.0 * s, ACC); } p.dot(cx, cy, 11.0 * s, col); p.ring(cx, cy, 10.5 * s, 1.0, [col[0] * 0.7, col[1] * 0.7, col[2] * 0.7, 1.0]); }
                Act::SizeBar => slider(r, "Cỡ nét", &format!("{:.1}", q.base * 2.0).replace('.', ","), ((q.base - SIZE_MIN) / (SIZE_MAX - SIZE_MIN)).sqrt()),
                Act::FadeBar => slider(r, "Độ đậm nhạt", &format!("{:.0}%", dam(q.color) * 100.0), 1.0 - muc(q.color) as f32 / 7.0),
                Act::ThickBar => slider(r, "Thanh đậm theo lực", &format!("{:.0}%", q.feel.contrast * 100.0), q.feel.contrast),
                Act::Dir => {
                    let y = cy; let (a, k) = (r[0] + 1.0 * s, 8.0 * s); p.round([a, y - k, a + 2.0 * k, y + k], 2.0 * s, if q.feel.direction { ACC } else { [0.55, 0.57, 0.6, 1.0] });
                    if q.feel.direction { p.poly(&[[a + 4.0 * s, y], [a + 7.0 * s, y + 3.5 * s], [a + 12.0 * s, y - 3.5 * s]], 1.8 * s, [1.0; 4]); } else { p.round([a + 1.2 * s, y - k + 1.2 * s, a + 2.0 * k - 1.2 * s, y + k - 1.2 * s], 1.0 * s, [1.0; 4]); }
                    p.text("Nét xuống đậm", &mid, [r[0] + 26.0 * s, r[1] + 5.0 * s, r[2], r[3]], TXT);
                }
                _ => {}
            } }
            p.round([14.0 * s, 424.0 * s, pan.w - 14.0 * s, pan.h - 14.0 * s], 2.0 * s, unit(face().board));
        })?;
        self.pop_dirty = false; Ok(())
    }
    // ---- bảng âm thanh ----
    unsafe fn tieng_mo(&mut self) -> Result<()> {
        if self.snd.is_none() { self.note = "Máy không có thiết bị phát âm thanh".into(); self.hud_dirty = true; return Ok(()); }
        self.lab.pop = false; self.xyz.pop = false; self.tieng = true; let s = self.s; self.pbtns.clear(); let mut add = |a, x: f32, y: f32, w: f32, h: f32| self.pbtns.push(Btn { r: [x * s, y * s, (x + w) * s, (y + h) * s], a, label: String::new() });
        add(Act::VolBar, 14.0, 12.0, 312.0, 48.0); for i in 0..3 { add(Act::Voice(i), 14.0 + 105.0 * i as f32, 72.0, 102.0, 30.0); } add(Act::Mute, 14.0, 112.0, 312.0, 30.0);
        self.pop = Some(self.g.panel(340.0 * s, 154.0 * s)?); self.pop_dirty = true; self.dirty = true; Ok(())
    }
    unsafe fn tieng_ve(&mut self) -> Result<()> {
        let (Some(pan), Some(q)) = (&self.pop, &self.snd) else { return Ok(()) }; let s = self.s; let (small, mid) = (self.g.font(12.0 * s, true)?, self.g.font(13.0 * s, false)?);
        self.g.draw(pan, |p| {
            p.round([0.0, 0.0, pan.w, pan.h], 4.0 * s, [0.72, 0.74, 0.77, 1.0]); p.round([1.0, 1.0, pan.w - 1.0, pan.h - 1.0], 3.5 * s, BAR);
            for b in &self.pbtns { let r = b.r; match b.a {
                Act::VolBar => { p.text("Âm lượng", &mid, [r[0], r[1] + 2.0 * s, r[2], r[3]], TXT); p.text(&if q.on { format!("{}%", q.vol) } else { "Tắt".into() }, &mid, [r[2] - 40.0 * s, r[1] + 2.0 * s, r[2], r[3]], SUB);
                    let y = r[1] + 34.0 * s; let (a, b) = (r[0] + 8.0 * s, r[2] - 8.0 * s); let x = a + (b - a) * q.vol as f32 / 100.0; let c = if q.on { ACC } else { [0.6, 0.63, 0.68, 1.0] }; p.poly(&[[a, y], [b, y]], 3.0 * s, [0.78, 0.8, 0.83, 1.0]); p.poly(&[[a, y], [x, y]], 3.0 * s, c); p.dot(x, y, 8.0 * s, c); p.dot(x, y, 3.5 * s, [1.0; 4]); }
                Act::Voice(k) => { let on = q.on && q.style == k; p.round(r, 3.0 * s, if on { SEL } else { [0.93, 0.935, 0.945, 1.0] }); p.text(["Tiếng gần", "Chỉ tiếng gõ", "Vang trong lớp"][k as usize], &small, r, if on { ACC } else { TXT }); }
                _ => { p.round(r, 3.0 * s, [0.93, 0.935, 0.945, 1.0]); p.text(if q.on { "Tắt tiếng" } else { "Bật tiếng" }, &small, r, TXT); }
            } }
        })?;
        self.pop_dirty = false; Ok(())
    }
    /// Lưu lựa chọn và phát thử một tiếng phấn.
    fn tieng_luu(&mut self) { if let Some(q) = &self.snd { q.set(); let _ = std::fs::write(sound_conf(), format!("{} {} {} 2", q.on as u8, q.vol, q.style)); q.send(Cmd::Auto(self.slots[self.cur].feel.kind, 400.0)); } self.bar_dirty = true; }
    fn slide(&mut self, a: Act, x: f32) {
        let Some(b) = self.pbtns.iter().find(|b| b.a == a) else { return }; let s = self.s;
        let t = ((x - self.pop_pos().0 - b.r[0] - 8.0 * s) / (b.r[2] - b.r[0] - 16.0 * s)).clamp(0.0, 1.0);
        if a == Act::VolBar { if let Some(q) = &mut self.snd { q.vol = (t * 100.0).round() as u8; q.on = q.vol > 0; q.set(); } self.pop_dirty = true; self.bar_dirty = true; self.dirty = true; return; }
         let q = &mut self.slots[self.cur];
        if a == Act::SizeBar { q.base = SIZE_MIN + (SIZE_MAX - SIZE_MIN) * t * t; } else if a == Act::FadeBar { q.color = tron(q.color, ((1.0 - t) * 7.0).round() as u8); } else { q.feel.contrast = (t * 20.0).round() / 20.0; }
        self.pop_dirty = true; self.bar_dirty = true; self.dirty = true;
    }
    unsafe fn message(&mut self, t: String) -> Result<()> {
        let s = self.s; let n = t.lines().count() as f32;
        let p = self.g.panel((760.0 * s).min(self.g.w as f32 - 20.0), (n * 21.0 + 44.0) * s)?; let f = self.g.font(15.0 * s, false)?;
        self.g.draw(&p, |q| { q.round([0.0, 0.0, p.w, p.h], 4.0 * s, [0.6, 0.62, 0.65, 1.0]); q.round([1.0, 1.0, p.w - 1.0, p.h - 1.0], 3.5 * s, [1.0; 4]); q.text(&t, &f, [24.0 * s, 20.0 * s, p.w - 12.0, p.h], TXT); })?;
        self.msg = Some((p, t)); self.dirty = true; Ok(())
    }

    // ---- tự đo: viết giả lập trên bảng trống rồi trên bảng 5.000 nét ----
    unsafe fn bench_start(&mut self) -> Result<()> {
        self.drag = Drag::None; self.msg = None; self.pop = None; self.sel.clear();
        let saved = std::mem::take(&mut self.b); let sv = self.v;
        self.v.page_h = PAGE_H0; self.v.oy = 0.0; self.fit(); self.g.select(u32::MAX - 1)?; self.g.reload(&[])?;
        self.bench = Some(Bench { step: 0, start: qpc(), res: vec![], saved, saved_view: sv, pen: 0, last: 0 }); self.clamp_view(); Ok(())
    }
    unsafe fn bench_end(&mut self, cancel: bool) -> Result<()> {
        let b = self.bench.take().unwrap(); let (ram_full, ws) = memory(); let (gpu, vram) = self.g.info();
        self.drag = Drag::None; self.b = b.saved; self.v = b.saved_view; self.ui = true; self.g.forget_all(); self.g.select(self.l.pages[self.p].0)?; self.clamp_view();
        self.bar_dirty = true; self.hud_dirty = true; self.gaps.clear(); self.lat.clear();
        if cancel { return Ok(()); }
        let per = 1000.0 / self.hz; let mut t = String::from("KẾT QUẢ ĐO (bút giả lập, 240 điểm/giây)\n");
        let _ = writeln!(t, "Màn {}×{} ở {:.0} Hz, card {}\n", self.g.w, self.g.h, self.hz, gpu);
        for p in &b.res {
            let miss = 100.0 * p.gaps.iter().filter(|g| **g > per * 1.5).count() as f32 / p.gaps.len().max(1) as f32;
            let _ = writeln!(t, "{}\n    95% khung dưới {:.1} ms, chậm nhất {:.1} ms, trễ nhịp {:.1}%, app tính {:.2} ms/khung", p.name, percentile(&p.gaps, 0.95), percentile(&p.gaps, 1.0), miss, percentile(&p.work, 0.95));
        }
        let w = b.res.iter().map(|p| percentile(&p.gaps, 0.95)).fold(0.0, f32::max);
        let _ = writeln!(t, "\nRAM với 5.000 nét: {}{ws:.0} MB tổng.  Bộ nhớ card: {:.0} MB", if ram_full > 0.0 { format!("{ram_full:.0} MB riêng, ") } else { String::new() }, vram as f64 / 1048576.0);
        let _ = writeln!(t, "{}", if w < 16.7 { "ĐẠT mức 16,7 ms." } else { "CHƯA ĐẠT mức 16,7 ms." });
        let dir = exe_dir();
        let saved = [dir, std::env::temp_dir()].iter().map(|d| d.join("ket-qua-do.txt")).find(|p| std::fs::write(p, t.replace('\n', "\r\n")).is_ok());
        if let Some(p) = saved { let _ = writeln!(t, "\nĐã lưu: {}", p.display()); }
        t.push_str("Bấm để đóng."); self.message(t)
    }
    unsafe fn bench_tick(&mut self) -> Result<()> {
        const NAMES: [&str; 4] = ["Bảng trống", "5.000 nét, viết ở đầu trang", "5.000 nét, viết ở cuối trang", "5.000 nét, cuộn từ cuối lên đầu"];
        let now = qpc(); let mut b = self.bench.take().unwrap(); let t = self.ms(b.start, now) / 1000.0; let dur = 3.5;
        if t > dur {
            if matches!(self.drag, Drag::Ink(..)) { self.ink_done()?; }
            b.step += 1; b.last = 0; b.pen = 0;
            if b.step == NAMES.len() { self.bench = Some(b); return self.bench_end(false); }
            if b.step == 1 { self.b = Board::default(); fill(&mut self.b, 5000, 65.0, SLOTS[1].feel); self.v.page_h = self.b.bottom + 600.0; self.g.reload(&self.b.segs)?; }
            self.v.oy = if b.step == 1 { 0.0 } else { self.b.bottom * self.v.zoom - self.g.h as f32 * 0.8 }; self.clamp_view();
            b.start = qpc(); self.bench = Some(b); self.dirty = true; return Ok(());
        }
        // 0,5 giây đầu để dựng ô, không tính
        if t > 0.5 && b.res.len() <= b.step { b.res.push(Phase { name: NAMES[b.step], gaps: vec![], work: vec![] }); b.last = 0; self.last_present = 0; }
        if t > 0.5 {
            if b.step == 3 { let top = (self.b.bottom * self.v.zoom - self.g.h as f32 * 0.8).max(0.0); self.v.oy = top * (1.0 - (t - 0.5) / (dur - 0.5)); self.clamp_view(); }
            else {
                let due = ((t - 0.5) * 240.0) as usize;
                while b.pen < due {
                    let k = b.pen % 110; let n = b.pen / 110;
                    if k == 0 { if matches!(self.drag, Drag::Ink(..)) { self.ink_done()?; } }
                    let (cx, cy) = (self.g.w as f32 * (0.12 + 0.12 * (n % 6) as f32), self.g.h as f32 * 0.5);
                    let a = k as f32 * 0.22; let q = self.world(cx + k as f32 * 1.6 * self.v.zoom, cy + a.sin() * 46.0 * self.v.zoom);
                    let pt = Pt { x: q[0], y: q[1], p: 0.5 + 0.35 * a.cos() };
                    match &mut self.drag { Drag::Ink(bd, s, ..) => bd.push(pt, s), _ => self.drag = Drag::Ink(Tay::new(SLOTS[1].base, SLOTS[1].feel, 0, 1.0 / self.v.zoom, pt), vec![], [WHITE, YELLOW, CYAN][n % 3], None) }
                    b.pen += 1;
                }
            }
        }
        self.bench = Some(b); self.dirty = true; Ok(())
    }

    fn groups(&self, ids: impl Iterator<Item = u32>) -> Groups {
        let (mut g, mut im): Groups = (vec![], vec![]);
        for i in ids { let q = &self.b.strokes[i as usize]; if q.img != NONE { im.push((q.img, q.bbox)); continue; } let v = &self.b.segs[q.first as usize..(q.first + q.count) as usize]; match g.iter_mut().find(|x| x.1 == q.color && x.2 == q.kind) { Some(x) => x.0.extend_from_slice(v), None => g.push((v.to_vec(), q.color, q.kind)) } }
        g.sort_by_key(|x| x.2 != TO); (g, im)
    }
    fn nodes(g: &Geo, pick: impl Fn(usize) -> bool, v: View, out: &mut Vec<Over>) {
        let pos = g.eval(); for i in 0..g.n.len() { if !pick(i) || !g.n[i].vis { continue; } let mut s = vec![]; g.build(i as u32, &pos, &mut s); let (c, k) = (g.n[i].pen.color, g.n[i].loai()); match out.iter_mut().find(|x| x.1 == c && x.2 == k) { Some(x) => x.0.extend(s), None => out.push((s, c, k, v)) } }
        // phần tô nằm dưới nét
        out.sort_by_key(|x| x.2 != TO);
    }
    unsafe fn draw_gear(&self, p: &Paint, f: &windows::Win32::Graphics::DirectWrite::IDWriteTextFormat) {
        let z = self.v.zoom; let ink = [0.10, 0.13, 0.12, 0.9]; let body = [0.93, 0.96, 0.94, 0.72]; let deg = |a: f32| -a.to_degrees();
        if let Some((c, a)) = self.gear.ruler {
            let q = self.screen(c); let (l, h) = (RULER[0] / 2.0 * z, RULER[1] / 2.0 * z); p.turn(Some((q[0], q[1], a))); p.round([-l, -h, l, h], 3.0, body); p.frame([-l, -h, l, h], 1.2, ink);
            // mỗi vạch lớn đúng một ô bảng
            let u = 55.0 * z; for i in 0..=100 { let x = -l + i as f32 * u / 5.0; let t = if i % 5 == 0 { 17.0 } else { 9.0 } * z; p.poly(&[[x, -h], [x, -h + t]], 1.1, ink); p.poly(&[[x, h], [x, h - t]], 1.1, ink); if i % 5 == 0 && i > 0 && i < 100 { p.text(&format!("{}", i / 5), f, [x - 20.0, -h + 15.0 * z, x + 20.0, -h + 15.0 * z + 16.0 * self.s], ink); } }
            for x in [-l + 40.0 * z, l - 40.0 * z] { p.dot(x, 0.0, 11.0 * self.s, [1.0, 1.0, 1.0, 0.95]); p.ring(x, 0.0, 11.0 * self.s, 1.6, ACC); }
            let d = (deg(a) + 720.0) % 180.0; p.text(&format!("{:.0}°", d), f, [-40.0, 4.0 * z, 40.0, 4.0 * z + 18.0 * self.s], ink); p.turn(None);
        }
        if let Some((c, a)) = self.gear.pro {
            let q = self.screen(c); let r = PRO_R * z; p.turn(Some((q[0], q[1], a))); let arc = |r: f32| -> Vec<P> { (0..=90).map(|i| { let t = std::f32::consts::PI * i as f32 / 90.0; [r * t.cos(), -r * t.sin()] }).collect() };
            p.fan(&arc(r), body); p.poly(&arc(r), 1.4, ink); p.poly(&[[-r, 0.0], [r, 0.0]], 1.4, ink); p.poly(&arc(r * 0.28), 1.0, ink);
            for i in 0..=36 { let t = std::f32::consts::PI * i as f32 / 36.0; let (s, co) = t.sin_cos(); let k = if i % 2 == 0 { 0.93 } else { 0.96 }; p.poly(&[[r * co, -r * s], [r * k * co, -r * k * s]], 1.1, ink); if i % 6 == 0 { p.poly(&[[r * 0.28 * co, -r * 0.28 * s], [r * 0.84 * co, -r * 0.84 * s]], 0.8, [0.10, 0.13, 0.12, 0.4]); }
                if i % 2 == 0 { let (x, y) = (r * 0.88 * co, -r * 0.88 * s); p.text(&format!("{}", i * 5), f, [x - 20.0, y - 9.0 * self.s, x + 20.0, y + 9.0 * self.s], ink); } }
            p.dot(0.0, 0.0, 3.5, [0.85, 0.1, 0.1, 1.0]); let y = -r - 26.0 * z; p.dot(0.0, y, 11.0 * self.s, [1.0, 1.0, 1.0, 0.95]); p.ring(0.0, y, 11.0 * self.s, 1.6, ACC); p.turn(None);
        }
        if let Some((c, r, a)) = self.gear.comp {
            let (n, t, k) = (self.screen(c), self.screen(plus(c, turn([r, 0.0], a))), self.screen(knob(c, r, a))); let s = self.s; let steel = [0.86, 0.89, 0.92, 1.0]; let dark = [0.25, 0.29, 0.33, 1.0];
            if let Drag::NeedleMove(..) = self.drag { let o = |q: P| [q[0] + 9.0 * s, q[1] + 12.0 * s]; for e in [n, t] { p.poly(&[o(k), o(e)], 8.0 * s, [0.0, 0.0, 0.0, 0.22]); } }
            for w in [7.0 * s, 5.0 * s] { let col = if w > 6.0 * s { dark } else { steel }; p.poly(&[k, n], w, col); p.poly(&[k, t], w, col); }
            // vòng mờ cho thấy phấn sẽ chạm vào đâu; kim đang nhấc thì cả compa có bóng
            let rr = r * z; let m = (rr * std::f32::consts::TAU / (14.0 * s)).clamp(24.0, 400.0) as i32; for i in 0..m { let t = std::f32::consts::TAU * i as f32 / m as f32; let e = t + 0.45 * std::f32::consts::TAU / m as f32; p.poly(&[[n[0] + rr * t.cos(), n[1] + rr * t.sin()], [n[0] + rr * e.cos(), n[1] + rr * e.sin()]], 1.2 * s, [1.0, 1.0, 1.0, 0.33]); }
            // đầu kẹp phấn cùng màu ô bút đang chọn
            let u = minus(t, k); let l = u[0].hypot(u[1]).max(1.0); let u = [u[0] / l, u[1] / l]; let b = [t[0] - u[0] * 46.0 * s, t[1] - u[1] * 46.0 * s]; let q = COLORS[mau_so(self.slots[self.cur].color) as usize]; p.poly(&[b, t], 11.0 * s, [q[0] * 0.6, q[1] * 0.6, q[2] * 0.6, 1.0]); p.poly(&[b, t], 9.0 * s, q);
            let g = self.screen(grip(c, r, a)); p.dot(g[0], g[1], 9.0 * s, [1.0; 4]); p.ring(g[0], g[1], 9.0 * s, 1.8 * s, ACC);
            p.dot(n[0], n[1], 4.0 * s, [0.85, 0.1, 0.1, 1.0]); p.dot(k[0], k[1], 15.0 * s, dark); p.dot(k[0], k[1], 13.0 * s, [1.0, 1.0, 1.0, 1.0]); p.ring(k[0], k[1], 7.0 * s, 1.8 * s, ACC);
            let m = [(n[0] + t[0]) / 2.0, (n[1] + t[1]) / 2.0]; let tx = format!("R = {:.1} ô", r / 55.0).replace('.', ","); p.round([m[0] - 40.0 * s, m[1] - 10.0 * s, m[0] + 40.0 * s, m[1] + 10.0 * s], 3.0, body); p.text(&tx, f, [m[0] - 60.0, m[1] - 9.0 * s, m[0] + 60.0, m[1] + 9.0 * s], ink);
        }
    }

    unsafe fn render(&mut self) -> Result<()> {
        let t0 = qpc();
        if self.bench.is_some() { self.bench_tick()?; } let bench = self.bench.is_some();
        if self.pop_dirty { self.draw_pop()?; } self.draw_entry()?; self.need_images();
        self.run_step(); let running = matches!(self.drag, Drag::Geo { run: Some(_), .. });
        let writing = !matches!(self.drag, Drag::None); if self.glide_y != 0.0 { self.glide(); } let gliding = self.glide_y != 0.0; let writing = writing || gliding; let mut again = false;
        if !writing && self.thumb_dirty && !bench && self.ui && self.side_on && self.ms(self.last_edit, t0) > 700.0 { self.make_thumb()?; }
        // mỗi ảnh thu nhỏ tốn 1 MB trên card, nên bài dài chỉ giữ những cái đang nhìn thấy
        if self.thumbs.len() > 48 && !writing { let hide: Vec<u32> = (0..self.l.pages.len()).filter(|&i| { let r = self.thumb_rect(i); r[3] < 0.0 || r[1] > self.g.h as f32 }).map(|i| self.l.pages[i].0).collect(); self.thumbs.retain(|u, _| !hide.contains(u)); self.thumb_ok.retain(|u| !hide.contains(u)); self.stale.retain(|u| !hide.contains(u)); }
        if !writing && !bench { while let Some(u) = self.stale.pop() { if let Some(i) = self.l.pages.iter().position(|q| q.0 == u) { let b = if i == self.p { &self.b } else { &self.l.pages[i].1 }; let o = self.thumbs.remove(&u); let t = self.g.thumb(b, (112.0 * self.s).floor(), self.thumb_h(), o)?; self.thumbs.insert(u, t); again = true; break; } } }
        if self.ui && self.side_on && !bench && !writing { for i in 0..self.l.pages.len() { let r = self.thumb_rect(i); let u = self.l.pages[i].0; if r[3] > 0.0 && r[1] < self.g.h as f32 && !self.thumbs.contains_key(&u) { let b = if i == self.p { &self.b } else { &self.l.pages[i].1 }; let t = self.g.thumb(b, (112.0 * self.s).floor(), self.thumb_h(), None)?; self.thumbs.insert(u, t); again = true; break; } } }
        if self.hud_dirty && self.ms(self.hud_t, t0) < 240.0 && self.hud_t != 0 && writing && !self.bar_dirty { /* chờ nhịp sau */ } else if !bench { self.draw_ui()?; if !self.hud_dirty { self.hud_t = t0; } }
        let nhac = self.bao_con();
        let v = self.v; let mut overs: Vec<Over> = vec![]; let mut imgs = vec![]; let shift = |x: Xf| View { ox: v.ox - x.d[0] * v.zoom, oy: v.oy - x.d[1] * v.zoom, zoom: v.zoom * x.k, page_h: v.page_h };
        let mut ring = None;
        match &self.drag {
            Drag::Shape { w0, now, .. } => { let old = &self.b.geo; let pos = old.eval(); let (a, b) = self.ngam(&pos, *w0, *now); let mut g = (**old).clone(); let n = g.n.len(); if self.shape == T::Line { bangphan::geo::duong_thang(&mut g, *w0, *now, if self.bat { self.px(14.0) } else { 0.0 }, self.geo_line(), self.pen()); } else { ve_khung(&mut g, self.shape, a, b, self.geo_line(), self.pen()); } Self::nodes(&g, |i| i >= n, v, &mut overs); if self.shape != T::Line && !matches!(b, Snap::New(K::Free, ..)) && !theo_khung(self.shape, a, b) { ring = Some(old.snap_pos(&pos, b)); } }
            Drag::Lab(a, b) => { let q = self.pen(); overs.push((self.lab_segs(*a, *b), q.color, q.feel.kind, v)); }
            Drag::Geo { g0, g, dirty, trail, .. } => { self.ten_anh(g0, g, dirty, &mut overs); let pen = self.pen(); for (_, t) in trail { if t.len() > 1 { let pts: Vec<Pt> = t.iter().map(|q| Pt { x: q[0], y: q[1], p: 0.5 }).collect(); overs.push((stroke_from(&pts, (pen.base * 0.7).max(1.0), Feel { direction: false, ..pen.feel }), pen.color, pen.feel.kind, v)); } } Self::nodes(g, |i| dirty[i], v, &mut overs) }
            Drag::SelMove { from, now, scale } => { let w = shift(self.sel_xf(*from, *now, *scale)); let (g, im) = self.groups(self.sel.iter().copied()); overs.extend(g.into_iter().map(|q| (q.0, q.1, q.2, w))); imgs.extend(im.into_iter().map(|q| (q.0, q.1, w, 0.0))); }
            Drag::Truc { g0, g, dirty, .. } => { self.ten_anh(g0, g, dirty, &mut overs); Self::nodes(g, |i| dirty[i], v, &mut overs) }
            Drag::To { g, id, item, moved, .. } => if *item == NONE || *moved { Self::nodes(g, |i| i == *id as usize, v, &mut overs); },
            Drag::Turn { c, a, .. } => self.xoay_anh(*c, *a, &mut overs, &mut imgs),
            Drag::Ink(_, _, c, _) => if let Some(n) = &self.d.nan { overs.push((n.net.clone(), *c, self.pen().feel.kind, v)); },
            _ => {}
        }
        self.xyz_ve(v, &mut overs);
        let kind = if bench { FINE } else { self.pen().feel.kind };
        let wet = match &self.drag { Drag::Ink(b, s, c, _) if self.d.nan.is_none() => Some((&s[..], b.tail(), *c, kind)), Drag::Arc { b, s, .. } => Some((&s[..], vec![b.tail()], self.pen().color, kind)), _ => None };
        let mut ps: Vec<Quad> = vec![];
        if self.ui && !bench {
            if let Some(p) = &self.side { ps.push(p.at(0.0, self.bar.h)); for (i, q) in self.l.pages.iter().enumerate() { let r = self.thumb_rect(i); if r[3] > self.bar.h && r[1] < self.g.h as f32 { if let Some(t) = self.thumbs.get(&q.0) { ps.push((t.srv.clone(), r)); } } } }
            if let Some(p) = &self.strip { ps.push(p.at(self.left(), self.bar.h)); }
            if let Some(p) = self.cd_anh() { ps.push(p); }
            ps.push(self.bar.at(0.0, 0.0)); ps.push(self.hud.at(0.0, self.g.h as f32 - self.hud.h));
        }
        let mut smp: Vec<Over> = vec![]; let flat = View { ox: 0.0, oy: 0.0, zoom: 1.0, page_h: 1e6 };
        if let Some(p) = &self.pop {
            let (x, y) = self.pop_pos(); let s = self.s; ps.push(p.at(x, y)); let q = self.slots[self.cur];
            if self.lab.pop { let (v, c, k) = self.lab_sample(x, y); smp.push((v, c, k, flat)); } else if !self.xyz.pop && !self.tieng {
            for k in 0..5u8 { let mut t = q; t.dash = 0; t.feel.kind = k; t.base = if k == MARKER { 7.0 } else { 3.2 }; let x0 = x + (24.0 + 76.0 * k as f32) * s; smp.push((sample(&t, x0, x0 + 50.0 * s, y + 34.0 * s, 9.0 * s, s), mau_so(q.color), k, flat)); }
            smp.push((sample(&q, x + 44.0 * s, x + 358.0 * s, y + 457.0 * s, 13.0 * s, v.zoom), q.color, q.feel.kind, flat)); }
        }
        if let Some(q) = self.anh_dem().filter(|_| !bench) { ps.push(q); }
        if let Some(e) = &self.entry { let (x, y) = self.entry_pos(); ps.push(e.p.at(x, y)); }
        if let Some((p, _)) = &self.msg { ps.push(p.at(((self.g.w as f32 - p.w) / 2.0).floor(), ((self.g.h as f32 - p.h) / 2.0).floor())); }
        // lớp dụng cụ nằm dưới thanh công cụ, nên có dụng cụ thì vẽ bảng trước rồi mới dán thanh
        let now = qpc(); self.laser.retain(|q| ((now - q.1) as f64 / self.freq) < 0.9 || matches!(self.drag, Drag::Laser) && ((now - q.1) as f64 / self.freq) < 1.2); if self.laser.iter().all(|q| q.0[0].is_nan()) && !matches!(self.drag, Drag::Laser) { self.laser.clear(); }
        let gear = self.gear.ruler.is_some() || self.gear.pro.is_some() || self.gear.comp.is_some(); let deco = !bench && (gear || nhac || self.ch.dau.is_some() || self.to_do_dang() || matches!(self.drag, Drag::Cat(..) | Drag::Slider(Act::CoTay)) || !self.laser.is_empty() || !self.sel.is_empty() || !self.got.is_empty() || !self.trace.is_empty() || ring.is_some() || self.tool == Tool::Oxy || self.ly_dang() || self.d.che.is_some() || (self.d.chinh || self.thpt.lg) && self.tool == Tool::Plot || matches!(self.drag, Drag::Mark(..) | Drag::Lasso(_) | Drag::Space(..)) || self.tool == Tool::Space);
        let mut sides: Vec<(u32, &Board, View)> = vec![];
        if !bench { let h = self.g.h as f32;
            let (mut oy, mut ph) = (v.oy, v.page_h); for q in &self.l.pages[self.p + 1..] { oy -= self.span(ph); if -oy >= h { break; } ph = page_height(q.1.bottom); sides.push((q.0, &q.1, View { oy, page_h: ph, ..v })); if sides.len() > 1 { break; } }
            if self.p > 0 && v.oy < 0.0 { let q = &self.l.pages[self.p - 1]; let ph = page_height(q.1.bottom); sides.push((q.0, &q.1, View { oy: v.oy + self.span(ph), page_h: ph, ..v })); } }
        self.more = self.g.frame(&self.b, &v, wet, &overs, &imgs, if deco { &[] } else { &ps }, if deco { &[] } else { &smp }, (!writing || gliding) && !bench, &sides)? || again || gliding;
        let sides2 = &sides;
        if deco {
            let f = self.g.font(12.0 * self.s, true)?; let s = self.s; let blue = [0.45, 0.75, 1.0, 1.0];
            self.g.overlay(|p| {
                self.draw_gear(p, &f); self.chon_ve(p); self.to_diem_ve(p); self.ve_truc(p); self.oxy_tay(p); self.ly_tay(p); self.bd_tay(p); self.ve_che(p, &f); if let Drag::Mark(a, b) = &self.drag { if dist(*a, *b) > self.px(18.0) { let (a, b) = (self.screen(*a), self.screen(*b)); p.frame([a[0].min(b[0]), a[1].min(b[1]), a[0].max(b[0]), a[1].max(b[1])], 1.2 * s, blue); } }
                if self.tool == Tool::Space && !matches!(self.drag, Drag::Space(..)) { for (b, oy) in std::iter::once((&self.b, v.oy)).chain(sides2.iter().map(|q| (q.1, q.2.oy))) { for q in de::parts(b) { let y = (q.y1 * v.zoom - oy).round(); if y < 0.0 || y > self.g.h as f32 + 60.0 * s { continue; } let t = self.row_btns(&q, oy); let x0 = LEFT_LINE * v.zoom - v.ox; p.poly(&[[x0, y], [t[3].1[2], y]], 1.0 * s, [0.45, 0.75, 1.0, 0.55]); p.text(&format!("{} dòng trống", q.blank()), &f, [t[0].1[0] - 110.0 * s, t[0].1[1] + 8.0 * s, t[0].1[0] - 8.0 * s, t[0].1[3]], [0.8, 0.92, 1.0, 1.0]);
                    for (k, r) in t { p.round(r, 3.0 * s, BAR); let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0); let d = 6.5 * s; match k { 1 | -1 => { p.poly(&[[cx - d, cy], [cx + d, cy]], 1.8 * s, TXT); if k == 1 { p.poly(&[[cx, cy - d], [cx, cy + d]], 1.8 * s, TXT); } } 5 => p.text("+5", &f, [r[0], r[1] + 8.0 * s, r[2], r[3]], TXT), _ => p.text("Gọn", &f, [r[0], r[1] + 8.0 * s, r[2], r[3]], TXT) } } } } }
                if let Drag::Turn { c, a0, a } = &self.drag { let q = self.screen(*c); let r = 34.0 * s; let t = [q[0] + (a0 + a).cos() * r * 2.0, q[1] + (a0 + a).sin() * r * 2.0]; p.ring(q[0], q[1], 4.0 * s, 1.5 * s, blue); p.poly(&[q, t], 1.2 * s, blue); p.dot(t[0], t[1], 8.0 * s, ACC); p.round([q[0] - 26.0 * s, q[1] + 10.0 * s, q[0] + 26.0 * s, q[1] + 30.0 * s], 3.0, BAR); p.text(&format!("{:.0}°", -a.to_degrees()), &f, [q[0] - 26.0 * s, q[1] + 10.0 * s, q[0] + 26.0 * s, q[1] + 30.0 * s], TXT); }
                else if !self.sel.is_empty() { if let Drag::None = self.drag { let k = self.screen(self.num_xoay()); p.dot(k[0], k[1], 8.0 * s, [1.0; 4]); p.ring(k[0], k[1], 8.0 * s, 2.0 * s, ACC); p.ring(k[0], k[1], 3.0 * s, 1.4 * s, ACC); }
                    let mut b = self.b.bounds(&self.sel); if let Drag::SelMove { from, now, scale } = &self.drag { let x = self.sel_xf(*from, *now, *scale); let (a, c) = (x.at([b.x0, b.y0]), x.at([b.x1, b.y1])); b = Rect { x0: a[0], y0: a[1], x1: c[0], y1: c[1] }; } let (a, c) = (self.screen([b.x0, b.y0]), self.screen([b.x1, b.y1])); let m = 10.0 * s; p.frame([a[0] - m, a[1] - m, c[0] + m, c[1] + m], 1.5 * s, blue); p.dot(c[0] + m, c[1] + m, 8.0 * s, [1.0; 4]); p.ring(c[0] + m, c[1] + m, 8.0 * s, 2.0 * s, ACC); }
                match &self.drag {
                    Drag::Lasso(v) => { let mut q: Vec<P> = v.iter().map(|q| self.screen(*q)).collect(); q.push(q[0]); p.poly(&q, 1.5 * s, blue); }
                    Drag::Space(a, b) => { let w = self.g.w as f32; let (a, b) = (self.screen([0.0, *a])[1], self.screen([0.0, *b])[1]); p.round([0.0, a.min(b), w, a.max(b)], 0.0, [0.45, 0.75, 1.0, 0.22]); for y in [a, b] { p.poly(&[[0.0, y], [w, y]], 1.5 * s, blue); } }
                    _ => {}
                }
                if !self.trace.is_empty() { let g = if let Drag::Geo { g, .. } = &self.drag { g } else { &*self.b.geo }; let pos = g.eval(); for &i in &self.trace { if let Some(q) = pos.get(i as usize).filter(|q| q[0].is_finite() && g.n[i as usize].vis) { let q = self.screen(*q); p.ring(q[0], q[1], 9.0 * s, 1.6 * s, [1.0, 0.75, 0.3, 1.0]); } } }
                let pos = self.b.geo.eval(); let chon: Vec<P> = self.got.iter().filter(|&&i| (i as usize) < pos.len()).map(|&i| bangphan::oxy::giua(&self.b.geo, i, &pos)).collect(); for q in chon.iter().chain(ring.iter()).chain(self.hits.iter().filter(|_| !matches!(self.drag, Drag::None))) { let q = self.screen(*q); p.ring(q[0], q[1], 13.0 * s, 2.0 * s, blue); }
                // vệt laser mờ dần rồi tự mất
                for w in self.laser.windows(2) { if w[0].0[0].is_nan() || w[1].0[0].is_nan() { continue; } let k = (1.0 - ((now - w[1].1) as f64 / self.freq / 0.9) as f32).clamp(0.0, 1.0); let (a, b) = (self.screen(w[0].0), self.screen(w[1].0)); p.poly(&[a, b], (2.0 + 5.0 * k) * s, [1.0, 0.15, 0.12, 0.85 * k]); }
                self.bao_ve(p); if let (Drag::Laser, Some(q)) = (&self.drag, self.laser.last()) { let q = self.screen(q.0); p.dot(q[0], q[1], 11.0 * s, [1.0, 0.15, 0.12, 0.3]); p.dot(q[0], q[1], 6.0 * s, [1.0, 0.2, 0.15, 1.0]); }
            })?;
            self.g.paste(&ps, &smp, &v);
        }
        let t1 = qpc(); self.g.present()?; let t2 = qpc();
        let work = self.ms(t0, t1); self.dirty = self.more || running || bench || nhac || !self.laser.is_empty();
        let gap = if self.last_present != 0 { Some(self.ms(self.last_present, t2)) } else { None }; self.last_present = t2;
        if let Some(b) = &mut self.bench {
            if let Some(p) = b.res.get_mut(b.step) { if b.last != 0 { if let Some(g) = gap { p.gaps.push(g); p.work.push(work); } } b.last = t2; }
        } else if writing {
            // khoảng nghỉ tay dài không phải là khung bị trễ
            if let Some(g) = gap { if g < 100.0 { push_cap(&mut self.gaps, g); push_cap(&mut self.work, work); } }
            if self.newest != 0 { let l = self.ms(self.newest, t2); if l < 1000.0 { push_cap(&mut self.lat, l); } self.newest = 0; }
            if self.stats { self.hud_dirty = true; }
        } else { self.last_present = 0; }
        Ok(())
    }
}
fn push_cap(v: &mut Vec<f32>, x: f32) { if v.len() >= 1200 { v.drain(..600); } v.push(x); }
fn memory() -> (f64, f64) {
    unsafe {
        let n = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
        let mut c = PROCESS_MEMORY_COUNTERS_EX { cb: n, ..Default::default() };
        let _ = GetProcessMemoryInfo(GetCurrentProcess(), &mut c as *mut _ as *mut PROCESS_MEMORY_COUNTERS, n);
        (c.PrivateUsage as f64 / 1048576.0, c.WorkingSetSize as f64 / 1048576.0)
    }
}
unsafe fn refresh(h: HWND) -> f32 {
    let mut mi = MONITORINFOEXW::default(); mi.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
    let mut dm = DEVMODEW { dmSize: std::mem::size_of::<DEVMODEW>() as u16, ..Default::default() };
    let _ = GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut mi as *mut _ as *mut MONITORINFO);
    if EnumDisplaySettingsW(PCWSTR(mi.szDevice.as_ptr()), ENUM_CURRENT_SETTINGS, &mut dm).as_bool() && dm.dmDisplayFrequency > 1 { dm.dmDisplayFrequency as f32 } else { 60.0 }
}
unsafe fn toggle_full(h: HWND) {
    thread_local! { static OLD: RefCell<Option<WINDOWPLACEMENT>> = const { RefCell::new(None) }; }
    let st = GetWindowLongPtrW(h, GWL_STYLE);
    if let Some(p) = OLD.with(|o| o.borrow_mut().take()) {
        SetWindowLongPtrW(h, GWL_STYLE, st | WS_OVERLAPPEDWINDOW.0 as isize); let _ = SetWindowPlacement(h, &p);
        let _ = SetWindowPos(h, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED);
    } else {
        let mut p = WINDOWPLACEMENT { length: std::mem::size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() }; let _ = GetWindowPlacement(h, &mut p);
        let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut mi);
        OLD.with(|o| *o.borrow_mut() = Some(p)); SetWindowLongPtrW(h, GWL_STYLE, st & !(WS_OVERLAPPEDWINDOW.0 as isize));
        let r = mi.rcMonitor; let _ = SetWindowPos(h, Some(HWND_TOP), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_FRAMECHANGED);
    }
}

/// Trang đang dạy, để mở lại đúng chỗ khi app phải khởi động lại.
static TRANG: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
const LAI: &str = "BANGPHAN_LAI";
fn giay() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) }
/// App hỏng giữa giờ dạy thì mở lại đúng bài, đúng trang. Hỏng liên tiếp trong 30 giây thì thôi, để còn đọc được lỗi.
pub fn mo_lai() -> bool {
    if std::env::var(LAI).ok().and_then(|t| t.split(' ').next()?.parse::<u64>().ok()).is_some_and(|t| giay().saturating_sub(t) < 30) { return false; }
    let Ok(e) = std::env::current_exe() else { return false }; std::process::Command::new(e).env(LAI, format!("{} {}", giay(), TRANG.load(std::sync::atomic::Ordering::Relaxed))).spawn().is_ok()
}
pub fn ghi_loi(t: &str) { if let Ok(p) = std::env::current_exe() { let _ = std::fs::write(p.with_file_name("loi.txt"), t); } }

pub unsafe fn run() -> Result<()> {
    let lai = std::env::var(LAI).ok();
    // mở app lần thứ hai: đưa cửa sổ đang dạy lên, không mở thêm
    if lai.is_none() && std::env::args().len() < 2 { if let Ok(h) = FindWindowW(w!("BangPhan"), None) { if IsIconic(h).as_bool() { let _ = ShowWindow(h, SW_RESTORE); } let _ = SetForegroundWindow(h); return Ok(()); } }
    // Zoom chia sẻ màn hình rất tốn CPU; luồng vẽ được ưu tiên hơn một bậc để nét không khựng
    let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
    let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED).ok()?;
    let inst: HINSTANCE = GetModuleHandleW(None)?.into();
    let wc = WNDCLASSW { lpfnWndProc: Some(wndproc), hInstance: inst, hIcon: LoadIconW(Some(inst), PCWSTR(1 as _)).unwrap_or_default(), lpszClassName: w!("BangPhan"), ..Default::default() };
    RegisterClassW(&wc);
    let hwnd = CreateWindowExW(WINDOW_EX_STYLE(0), w!("BangPhan"), w!("Bảng phấn"), WS_OVERLAPPEDWINDOW, CW_USEDEFAULT, CW_USEDEFAULT, 1280, 800, None, None, Some(inst), None)?; DragAcceptFiles(hwnd, true);
    // Wine (chỉ dùng để thử trên Linux) chưa có hàm này
    let wine = windows::Win32::System::LibraryLoader::GetProcAddress(GetModuleHandleW(w!("ntdll.dll"))?, windows::core::s!("wine_get_version")).is_some();
    if !wine { for f in [FEEDBACK_PEN_BARRELVISUALIZATION, FEEDBACK_PEN_TAP, FEEDBACK_PEN_DOUBLETAP, FEEDBACK_PEN_PRESSANDHOLD, FEEDBACK_PEN_RIGHTTAP] {
        let off = windows::core::BOOL(0); let _ = SetWindowFeedbackSetting(hwnd, f, 0, 4, Some(&off as *const _ as _));
    } }
    let _ = ShowWindow(hwnd, SW_SHOWMAXIMIZED);
    let mut r = RECT::default(); GetClientRect(hwnd, &mut r)?;
    let g = Gpu::new(hwnd, r.right.max(64), r.bottom.max(64))?; let (bar, hud) = (g.panel(8.0, 8.0)?, g.panel(8.0, 8.0)?); let mut fr = 0; let _ = QueryPerformanceFrequency(&mut fr);
    lewis::dat_noi_doi(std::fs::read_to_string(cho_conf()).is_ok_and(|t| t.trim() == "noi doi"));
    if let Some(f) = load_face() { set_face(f); } set_auto_name(std::fs::read_to_string(name_conf()).is_ok_and(|t| t.trim() == "co"));
    let mut a = App {
        d: Default::default(),
        lab: Default::default(), xyz: Default::default(), thpt: Default::default(), to: Default::default(),
        entry: None, typed: Default::default(), load: Loader::new(hwnd), bad: vec![], thumb_ok: vec![], asked: vec![], lesson: 0, board_pdf: !std::fs::read_to_string(pdf_conf()).is_ok_and(|t| t.trim() == "giay"), pdf: None, edge: false, letter: b'A', bat: !std::fs::read_to_string(bat_conf()).is_ok_and(|t| t.trim() == "tat"), tip: std::fs::read_to_string(tip_conf()).ok().and_then(|t| t.trim().parse().ok()).filter(|k| *k < 3).unwrap_or(0), trace: vec![], run_id: 0, run_hold: false,
        hwnd, g, b: Board::default(), v: View { ox: 0.0, oy: 0.0, zoom: 1.0, page_h: PAGE_H0 }, freq: fr as f64, hz: refresh(hwnd), s: GetDpiForWindow(hwnd).max(96) as f32 / 96.0,
        want: None, exp: None, tex: load_tex(), l: Lesson::default(), p: 0, saver: None, stale: vec![], glide_y: 0.0, glide_f: 0.0, glide_t: 0, thumbs: Default::default(), thumb_dirty: false, last_edit: 0,
        tool: Tool::Pen, vua: None, tieng: false, cd: Default::default(), shape: T::Seg, line: 0, got: vec![], erase: chon::Chon::moi().0, ch: chon::Chon::moi().1, sel: vec![], ten: vec![], clip: vec![], clip_seq: 0, gear: Gear { ruler: None, pro: None, comp: None }, laser: vec![], hover: None,
        slots: load_slots(), cur: 1, pop: None, pbtns: vec![], pop_dirty: false, drag: Drag::None,
        btns: vec![], seps: vec![], bar, hud, strip: None, sbtns: vec![], side: None, side_on: true, side_y: 0.0, side_add: Btn { r: [0.0; 4], a: Act::AddPage, label: String::new() },
        msg: None, ui: true, bar_dirty: true, hud_dirty: true, hud_t: 0, stats: false, note: String::new(),
        dirty: true, more: false, bench: None, gaps: vec![], lat: vec![], work: vec![], last_present: 0, newest: 0, pen_seen: 0, cursor_key: (255, 0, 0, 0), hits: vec![], snd: load_sound(), heard: ([0.0; 2], 0),
    };
    if let Some(q) = &a.snd { q.wake(); }
    a.layout()?; a.fit(); a.v.oy = -1e9; a.clamp_view(); a.title(); let args: Vec<String> = std::env::args().skip(1).collect();
    // mở lại đúng bài đang dạy dở lần trước
    if args.iter().any(|x| x == "--do") { a.bench_start()?; } else { let f = args.first().map(PathBuf::from).filter(|p| p.exists()); let pdf = f.as_ref().is_some_and(|f| f.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf"))); if pdf { a.drop_files(f.into_iter().collect())?; } else if let Some(f) = f.or_else(|| recents().first().cloned()) { a.open(&f)?; } }
    if let Some(t) = lai { if let Some(p) = t.split(' ').nth(1).and_then(|p| p.parse().ok()) { a.goto(p)?; } a.note = "Vừa có lỗi, đã mở lại bài".into(); a.hud_dirty = true; }
    match a.chay() { Ok(()) => Ok(()), Err(e) => { let _ = a.up(); a.close_lesson(); ghi_loi(&e.to_string()); if mo_lai() { Ok(()) } else { Err(e) } } }
}
impl App { unsafe fn chay(&mut self) -> Result<()> {
    let a = self; let hwnd = a.hwnd; let mut ready = a.g.wait.is_invalid();
    loop {
        // không có việc thì ngủ hẳn, CPU về 0; chỉ hẹn giờ khi ảnh thu nhỏ còn chờ vẽ lại
        let hen = a.tick()?;
        if !(a.dirty && ready) {
            let hs = [a.g.wait]; let hs: &[HANDLE] = if ready { &[] } else { &hs }; let wait = a.thumb_dirty && a.ui && a.side_on && a.bench.is_none();
            match MsgWaitForMultipleObjectsEx(Some(hs), if wait { hen.min(800) } else { hen }, QS_ALLINPUT, MWMO_INPUTAVAILABLE) { WAIT_OBJECT_0 if !ready => ready = true, WAIT_TIMEOUT if wait => { a.dirty = true; a.hud_dirty = true; } _ => {} }
        }
        let mut m = MSG::default();
        while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
            if m.message == WM_QUIT { if a.bench.is_some() { a.bench_end(true)?; } if let Some(rx) = a.exp.take() { let _ = rx.recv(); } a.up()?; a.close_lesson(); return Ok(()); }
            let _ = TranslateMessage(&m); DispatchMessageW(&m);
        }
        let evs = EV.with(|q| std::mem::take(&mut *q.borrow_mut()));
        for e in evs { a.event(e)?; }
        if a.dirty && ready { if IsIconic(hwnd).as_bool() { a.dirty = false; continue; } a.render()?; ready = a.g.wait.is_invalid(); TRANG.store(a.p, std::sync::atomic::Ordering::Relaxed); }
    }
} }
