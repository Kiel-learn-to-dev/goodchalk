//! Cửa sổ, bút, nút bấm và phần tự đo.
use crate::gpu::*;
use bangphan::*;
use std::cell::RefCell;
use std::fmt::Write as _;
use windows::core::{w, Result, HSTRING, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows::Win32::System::ProcessStatus::*;
use windows::Win32::System::Threading::GetCurrentProcess;
use windows::Win32::UI::Controls::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Input::Pointer::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy)]
struct In { x: f32, y: f32, p: f32, t: i64, pen: bool, pressure: bool, erase: bool }
enum Ev { Down(In), Move(In), Up, MidDown(f32, f32), MidMove(f32, f32), MidUp, Wheel(f32, bool, f32, f32), Key(u16, bool), Size, Paint }
thread_local! { static EV: RefCell<Vec<Ev>> = const { RefCell::new(Vec::new()) }; }
fn post(e: Ev) { EV.with(|q| q.borrow_mut().push(e)); }

pub fn fatal(m: &str) { unsafe { MessageBoxW(None, &HSTRING::from(format!("Trang thử không chạy được:\n{m}")), w!("Bảng phấn"), MB_ICONERROR); } }
fn qpc() -> i64 { let mut v = 0; unsafe { let _ = QueryPerformanceCounter(&mut v); } v }
fn lo(l: LPARAM) -> f32 { (l.0 & 0xffff) as i16 as f32 }
fn hi(l: LPARAM) -> f32 { ((l.0 >> 16) & 0xffff) as i16 as f32 }

unsafe fn pen_in(h: HWND, i: &POINTER_PEN_INFO) -> In {
    let pi = &i.pointerInfo;
    let mut pt = pi.ptPixelLocation; let (sx, sy) = (pt.x as f32, pt.y as f32);
    let _ = ScreenToClient(h, &mut pt);
    let (mut x, mut y) = (pt.x as f32, pt.y as f32);
    // toạ độ mịn hơn một điểm ảnh, chỉ dùng khi khớp với toạ độ Windows báo
    let (mut dr, mut sr) = (RECT::default(), RECT::default());
    if GetPointerDeviceRects(pi.sourceDevice, &mut dr, &mut sr).is_ok() && dr.right > dr.left && dr.bottom > dr.top {
        let fx = sr.left as f32 + (pi.ptHimetricLocation.x - dr.left) as f32 * (sr.right - sr.left) as f32 / (dr.right - dr.left) as f32;
        let fy = sr.top as f32 + (pi.ptHimetricLocation.y - dr.top) as f32 * (sr.bottom - sr.top) as f32 / (dr.bottom - dr.top) as f32;
        if (fx - sx).abs() < 1.6 && (fy - sy).abs() < 1.6 { x += fx - sx; y += fy - sy; }
    }
    let has = i.penMask & PEN_MASK_PRESSURE != 0;
    let t = if pi.PerformanceCount != 0 { pi.PerformanceCount as i64 } else { qpc() };
    In { x, y, p: if has { i.pressure as f32 / 1024.0 } else { 0.5 }, t, pen: true, pressure: has, erase: i.penFlags & (PEN_FLAG_BARREL | PEN_FLAG_INVERTED | PEN_FLAG_ERASER) != 0 }
}
unsafe fn mouse_in(l: LPARAM, erase: bool) -> In { In { x: lo(l), y: hi(l), p: 0.5, t: qpc(), pen: false, pressure: false, erase } }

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
                        WM_POINTERUP => post(Ev::Up),
                        _ => for i in v[..(n as usize).min(v.len())].iter().rev() { if i.pointerInfo.pointerFlags.0 & POINTER_FLAG_INCONTACT.0 != 0 { post(Ev::Move(pen_in(h, i))); } }
                    }
                    return LRESULT(0);
                }
            }
        }
        WM_POINTERCAPTURECHANGED => { post(Ev::Up); return LRESULT(0); }
        0x02CC => return LRESULT(0x0001_0019), // tắt nhấn giữ, gợn sóng và vuốt nhanh của bút
        WM_LBUTTONDOWN | WM_RBUTTONDOWN => { SetCapture(h); post(Ev::Down(mouse_in(l, m == WM_RBUTTONDOWN))); return LRESULT(0); }
        WM_MBUTTONDOWN => { SetCapture(h); post(Ev::MidDown(lo(l), hi(l))); return LRESULT(0); }
        WM_MOUSEMOVE => {
            if wp.0 & 0x3 != 0 { post(Ev::Move(mouse_in(l, wp.0 & 0x2 != 0))); } else if wp.0 & 0x10 != 0 { post(Ev::MidMove(lo(l), hi(l))); }
            return LRESULT(0);
        }
        WM_LBUTTONUP | WM_RBUTTONUP => { let _ = ReleaseCapture(); post(Ev::Up); return LRESULT(0); }
        WM_MBUTTONUP => { let _ = ReleaseCapture(); post(Ev::MidUp); return LRESULT(0); }
        WM_MOUSEWHEEL => { let mut p = POINT { x: lo(l) as i32, y: hi(l) as i32 }; let _ = ScreenToClient(h, &mut p); post(Ev::Wheel(((wp.0 >> 16) & 0xffff) as i16 as f32 / 120.0, wp.0 & 0x8 != 0, p.x as f32, p.y as f32)); return LRESULT(0); }
        WM_KEYDOWN => { post(Ev::Key(wp.0 as u16, GetKeyState(VK_CONTROL.0 as i32) < 0)); return LRESULT(0); }
        WM_SIZE => { post(Ev::Size); return LRESULT(0); }
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => { let _ = ValidateRect(Some(h), None); post(Ev::Paint); return LRESULT(0); }
        WM_DESTROY => { PostQuitMessage(0); return LRESULT(0); }
        _ => {}
    }
    DefWindowProcW(h, m, wp, l)
}

#[derive(Clone, Copy, PartialEq)]
enum Act { Slot(u8), Pen, Kind(u8), Color(u8), SizeBar, ThickBar, Dir, Eraser, Figure, Undo, Redo, Fill, Bench, Clear, Hide }
struct Btn { r: [f32; 4], a: Act, label: String }
#[derive(PartialEq, Clone, Copy)]
enum Tool { Pen, Eraser, Figure }
enum Drag { None, Ink(Builder, Vec<Seg>, u8), Erase(Vec<u32>), Handle(usize), Slider(Act), Pan(f32, f32) }

struct Phase { name: &'static str, gaps: Vec<f32>, work: Vec<f32> }
struct Bench { step: usize, start: i64, res: Vec<Phase>, saved: Board, saved_view: View, pen: usize, last: i64 }

struct App {
    hwnd: HWND, g: Gpu, b: Board, v: View, freq: f64, hz: f32, s: f32,
    tool: Tool, slots: [Slot; 10], cur: usize, pop: Option<Panel>, pbtns: Vec<Btn>, pop_dirty: bool, drag: Drag, fig: Option<Figure>, fw: Vec<Seg>, fy: Vec<Seg>,
    btns: Vec<Btn>, seps: Vec<[f32; 3]>, bar: Panel, hud: Panel, msg: Option<(Panel, String)>, ui: bool, bar_dirty: bool, hud_dirty: bool, hud_t: i64,
    dirty: bool, more: bool, bench: Option<Bench>, gaps: Vec<f32>, lat: Vec<f32>, work: Vec<f32>, last_present: i64, newest: i64, pen_seen: u8,
}

/// Một ô bút: loại đầu bút, màu, cỡ (nửa bề rộng nét) và mức thanh đậm riêng.
#[derive(Clone, Copy)]
struct Slot { color: u8, base: f32, feel: Feel }
const fn slot(color: u8, base: f32, kind: u8, contrast: f32) -> Slot { Slot { color, base, feel: Feel { contrast, direction: false, kind } } }
const SLOTS: [Slot; 10] = [slot(WHITE, 2.2, 0, 0.6), slot(WHITE, 3.4, 0, 0.6), slot(WHITE, 6.0, 0, 0.6), slot(YELLOW, 2.2, 0, 0.6), slot(YELLOW, 3.4, 0, 0.6),
    slot(CYAN, 2.2, 0, 0.6), slot(CYAN, 3.4, 0, 0.6), slot(7, 3.4, 0, 0.6), slot(WHITE, 5.0, CHISEL, 0.4), slot(YELLOW, 14.0, MARKER, 0.0)];
const SIZE_MIN: f32 = 0.8;
const SIZE_MAX: f32 = 20.0;
fn conf() -> std::path::PathBuf { std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir).join("BangPhan-but.txt") }
fn load_slots() -> [Slot; 10] {
    let mut o = SLOTS; let Ok(t) = std::fs::read_to_string(conf()) else { return o };
    for (q, l) in o.iter_mut().zip(t.lines()) {
        let v: Vec<f32> = l.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        if let [c, b, k, t, d] = v[..] { if (0.0..30.0).contains(&c) && (0.0..5.0).contains(&k) && b.is_finite() && t.is_finite() {
            *q = Slot { color: c as u8, base: b.clamp(SIZE_MIN, SIZE_MAX), feel: Feel { contrast: t.clamp(0.0, 1.0), direction: d > 0.5, kind: k as u8 } };
        } }
    }
    o
}
fn save_slots(v: &[Slot; 10]) {
    let t: String = v.iter().map(|q| format!("{} {} {} {} {}\n", q.color, q.base, q.feel.kind, q.feel.contrast, q.feel.direction as u8)).collect(); let _ = std::fs::write(conf(), t);
}
/// Nét mẫu: đưa lên nhẹ, kéo xuống mạnh, để thấy rõ thanh đậm.
fn sample(q: &Slot, x0: f32, x1: f32, y: f32, amp: f32, k: f32) -> Vec<Seg> {
    let n = 60; let pts: Vec<Pt> = (0..=n).map(|i| { let t = i as f32 / n as f32; let a = t * 12.0; Pt { x: x0 + (x1 - x0) * t, y: y - amp * a.sin(), p: 0.5 - 0.32 * a.cos() } }).collect();
    stroke_from(&pts, q.base * k, q.feel)
}
const BAR: [f32; 4] = [0.969, 0.973, 0.98, 1.0];
const LINE: [f32; 4] = [0.85, 0.86, 0.88, 1.0];
const TXT: [f32; 4] = [0.13, 0.14, 0.16, 1.0];
const SUB: [f32; 4] = [0.36, 0.38, 0.42, 1.0];
const SEL: [f32; 4] = [0.85, 0.91, 0.98, 1.0];
const ACC: [f32; 4] = [0.04, 0.38, 0.77, 1.0];

/// Biểu tượng nét mảnh trong khung 20 × 20.
unsafe fn icon(p: &Paint, a: Act, x: f32, y: f32, k: f32, c: [f32; 4]) {
    let l = |v: &[[f32; 2]]| { let q: Vec<[f32; 2]> = v.iter().map(|q| [x + q[0] * k, y + q[1] * k]).collect(); p.poly(&q, 1.4 * k, c); };
    match a {
        Act::Undo => { l(&[[4., 7.], [12., 7.], [15.5, 8.6], [16.5, 11.5], [15.5, 14.4], [12., 16.], [7., 16.]]); l(&[[8., 3.], [4., 7.], [8., 11.]]); }
        Act::Redo => { l(&[[16., 7.], [8., 7.], [4.5, 8.6], [3.5, 11.5], [4.5, 14.4], [8., 16.], [13., 16.]]); l(&[[12., 3.], [16., 7.], [12., 11.]]); }
        Act::Eraser => { l(&[[8., 16.5], [3., 11.5], [11.5, 3.], [17., 8.5], [9., 16.5], [17., 16.5]]); l(&[[7., 7.5], [12.5, 13.]]); }
        Act::Figure => { p.ring(x + 7. * k, y + 10. * k, 5. * k, 1.4 * k, c); l(&[[3., 2.4], [19., 10.], [3., 17.6]]); }
        Act::Fill => for i in 0..3 { let t = 4. + 6. * i as f32; l(&[[2., t + 1.5], [5., t - 1.5], [8., t + 1.5], [11., t - 1.5], [14., t + 1.5], [17., t - 1.5]]); },
        Act::Bench => { p.ring(x + 10. * k, y + 11.5 * k, 6.3 * k, 1.4 * k, c); l(&[[10., 11.5], [10., 8.]]); l(&[[8., 2.5], [12., 2.5]]); }
        Act::Clear => { l(&[[3., 5.], [17., 5.]]); l(&[[5., 5.], [6., 17.], [14., 17.], [15., 5.]]); l(&[[8., 5.], [8., 2.7], [12., 2.7], [12., 5.]]); }
        Act::Hide => l(&[[4., 13.], [10., 7.], [16., 13.]]),
        _ => {}
    }
}

impl App {
    fn ms(&self, a: i64, b: i64) -> f32 { ((b - a) as f64 * 1000.0 / self.freq) as f32 }
    fn world(&self, x: f32, y: f32) -> [f32; 2] { [(x + self.v.ox) / self.v.zoom, (y + self.v.oy) / self.v.zoom] }
    fn clamp_view(&mut self) {
        let (w, h) = (self.g.w as f32, self.g.h as f32); let pw = PAGE_W * self.v.zoom;
        self.v.ox = if pw <= w { -((w - pw) / 2.0) } else { self.v.ox.clamp(0.0, pw - w) }.round();
        self.v.oy = { let top = if self.ui && self.bench.is_none() { -self.bar.h } else { 0.0 }; self.v.oy.clamp(top, (self.v.page_h * self.v.zoom - h * 0.6).max(0.0)) }.round();
        self.dirty = true;
    }
    fn fit(&mut self) { self.v.zoom = (self.g.w as f32 / PAGE_W).clamp(0.2, 4.0); self.clamp_view(); }
    fn grow(&mut self, y: f32) { if y > self.v.page_h - 500.0 { self.v.page_h = y + PAGE_H0 * 0.6; } }

    unsafe fn layout(&mut self) -> Result<()> {
        let s = self.s; let h = 54.0 * s; self.btns.clear();
        let mut items: Vec<(Act, &str, f32)> = vec![(Act::Undo, "Hoàn tác", 60.0), (Act::Redo, "Làm lại", 60.0)];
        // số âm: khoảng ngăn nhóm phía trước nút
        for i in 0..10 { items.push((Act::Slot(i), "", if i == 0 { -34.0 } else { 34.0 })); }
        items.extend([(Act::Eraser, "Tẩy", -56.0), (Act::Figure, "Tiếp tuyến", 68.0),
            (Act::Fill, "+5.000 nét", -72.0), (Act::Bench, "Tự đo", 56.0), (Act::Clear, "Xóa bảng", 62.0), (Act::Hide, "Ẩn (Tab)", 60.0)]);
        let gap = 17.0 * s; let (mut x, mut y) = (8.0 * s, 4.0 * s); let maxw = self.g.w as f32 - 8.0 * s; self.seps.clear();
        for (a, l, w) in items {
            let new = w < 0.0; let w = w.abs() * s;
            if x + w + if new { gap } else { 0.0 } > maxw { x = 8.0 * s; y += h + 2.0 * s; }
            else if new { self.seps.push([x + gap / 2.0, y + 9.0 * s, y + h - 9.0 * s]); x += gap; }
            self.btns.push(Btn { r: [x, y, x + w, y + h], a, label: l.to_string() }); x += w;
        }
        self.bar = self.g.panel(self.g.w as f32, y + h + 5.0 * s)?; self.hud = self.g.panel(self.g.w as f32, 26.0 * s)?;
        self.bar_dirty = true; self.hud_dirty = true; self.clamp_view(); Ok(())
    }

    unsafe fn draw_ui(&mut self) -> Result<()> {
        let s = self.s;
        if self.bar_dirty && self.ui {
            let small = self.g.font(11.0 * s, true)?;
            self.g.draw(&self.bar, |p| {
                p.round([0.0, 0.0, self.bar.w, self.bar.h], 0.0, BAR);
                p.round([0.0, self.bar.h - 1.0, self.bar.w, self.bar.h], 0.0, LINE);
                for q in &self.seps { p.round([q[0].floor(), q[1], q[0].floor() + 1.0, q[2]], 0.0, LINE); }
                for b in &self.btns {
                    let r = b.r; let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
                    if let Act::Slot(i) = b.a {
                        let q = &self.slots[i as usize]; let rad = (4.5 + 6.5 * ((q.base - SIZE_MIN) / 9.0).clamp(0.0, 1.0).sqrt()) * s; let col = COLORS[q.color as usize];
                        if self.tool == Tool::Pen && self.cur == i as usize { p.ring(cx, cy, rad + 3.5 * s, 2.0 * s, ACC); }
                        p.dot(cx, cy, rad, col); p.ring(cx, cy, rad - 0.5, 1.0, [col[0] * 0.62, col[1] * 0.62, col[2] * 0.62, 1.0]);
                        continue;
                    }
                    let on = match b.a { Act::Eraser => self.tool == Tool::Eraser, Act::Figure => self.tool == Tool::Figure , _ => false };
                    if on { p.round([r[0] + 1.0, r[1], r[2] - 1.0, r[3]], 3.0 * s, SEL); }
                    let low = [r[0], r[3] - 20.0 * s, r[2], r[3] - 3.0 * s];
                    match b.a {
                        a => { icon(p, a, cx - 10.0 * s, r[1] + 8.0 * s, s, if on { ACC } else { TXT }); p.text(&b.label, &small, low, if on { ACC } else { SUB }); }
                    }
                }
            })?;
            self.bar_dirty = false;
        }
        if self.hud_dirty && self.ui {
            let (ram, ws) = memory(); let (_, vram) = self.g.info(); let mut t = String::new(); let per = 1000.0 / self.hz;
            t.push_str(match self.pen_seen { 0 => "Bút: chưa thấy", 1 => "Bút: đang nhận như CHUỘT, không có lực nhấn", 2 => "Bút: có, nhưng KHÔNG có lực nhấn", _ => "Bút: có lực nhấn" });
            let _ = write!(t, "     Số nét: {}     Màn: {:.0} Hz", self.b.alive, self.hz);
            if self.gaps.len() > 10 { let _ = write!(t, "     Khung hình: {:.1} ms, 95% dưới {:.1} ms, trễ nhịp {:.1}%", percentile(&self.gaps, 0.5), percentile(&self.gaps, 0.95), 100.0 * self.gaps.iter().filter(|g| **g > per * 1.5).count() as f32 / self.gaps.len() as f32); }
            if !self.lat.is_empty() { let _ = write!(t, "     Nhận bút tới gửi khung: {:.1} ms", percentile(&self.lat, 0.5)); }
            let _ = write!(t, "     RAM: {:.0} MB     Card đồ họa: {:.0} MB", if ram > 0.0 { ram } else { ws }, vram as f64 / 1048576.0);
            let f = self.g.font(12.0 * s, false)?;
            self.g.draw(&self.hud, |p| { p.round([0.0, 0.0, self.hud.w, self.hud.h], 0.0, BAR); p.round([0.0, 0.0, self.hud.w, 1.0], 0.0, LINE); p.text(&t, &f, [12.0 * s, 5.0 * s, self.hud.w, self.hud.h], SUB); })?;
            self.hud_dirty = false;
        }
        Ok(())
    }
    /// Bảng chọn bút: loại đầu bút, 30 màu, thanh trượt cỡ nét và thanh đậm.
    unsafe fn open_pop(&mut self) -> Result<()> {
        let s = self.s; self.pbtns.clear(); let mut add = |a, x: f32, y: f32, w: f32, h: f32| self.pbtns.push(Btn { r: [x * s, y * s, (x + w) * s, (y + h) * s], a, label: String::new() });
        for i in 0..5 { add(Act::Kind(i), 14.0 + 76.0 * i as f32, 14.0, 70.0, 62.0); }
        for i in 0..30 { add(Act::Color(i), 13.0 + 37.6 * (i % 10) as f32, 86.0 + 34.0 * (i / 10) as f32, 37.6, 34.0); }
        add(Act::SizeBar, 14.0, 194.0, 374.0, 46.0); add(Act::ThickBar, 14.0, 242.0, 374.0, 46.0); add(Act::Dir, 14.0, 292.0, 374.0, 28.0);
        self.pop = Some(self.g.panel(402.0 * s, 408.0 * s)?); self.pop_dirty = true; self.dirty = true; Ok(())
    }
    fn pop_pos(&self) -> (f32, f32) {
        let x = self.btns.iter().find(|b| b.a == Act::Slot(self.cur as u8)).map_or(0.0, |b| b.r[0]) - 40.0 * self.s;
        (x.min(self.g.w as f32 - 410.0 * self.s).max(6.0).floor(), (self.bar.h + 4.0 * self.s).floor())
    }
    unsafe fn draw_pop(&mut self) -> Result<()> {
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
                    p.round([r[0], r[1], r[2], r[1] + 40.0 * s], 2.0 * s, [0.012, 0.431, 0.204, 1.0]); p.text(KINDS[k as usize], &small, [r[0] - 3.0 * s, r[1] + 42.0 * s, r[2] + 3.0 * s, r[3]], if on { ACC } else { TXT });
                }
                Act::Color(c) => { let col = COLORS[c as usize]; if q.color == c { p.ring(cx, cy, 14.0 * s, 2.0 * s, ACC); } p.dot(cx, cy, 11.0 * s, col); p.ring(cx, cy, 10.5 * s, 1.0, [col[0] * 0.7, col[1] * 0.7, col[2] * 0.7, 1.0]); }
                Act::SizeBar => slider(r, "Cỡ nét", &format!("{:.1}", q.base * 2.0).replace('.', ","), ((q.base - SIZE_MIN) / (SIZE_MAX - SIZE_MIN)).sqrt()),
                Act::ThickBar => slider(r, "Thanh đậm theo lực nhấn", &format!("{:.0}%", q.feel.contrast * 100.0), q.feel.contrast),
                Act::Dir => {
                    let y = cy; let (a, k) = (r[0] + 1.0 * s, 8.0 * s); p.round([a, y - k, a + 2.0 * k, y + k], 2.0 * s, if q.feel.direction { ACC } else { [0.55, 0.57, 0.6, 1.0] });
                    if q.feel.direction { p.poly(&[[a + 4.0 * s, y], [a + 7.0 * s, y + 3.5 * s], [a + 12.0 * s, y - 3.5 * s]], 1.8 * s, [1.0; 4]); } else { p.round([a + 1.2 * s, y - k + 1.2 * s, a + 2.0 * k - 1.2 * s, y + k - 1.2 * s], 1.0 * s, [1.0; 4]); }
                    p.text("Nét kéo xuống tự đậm hơn", &mid, [r[0] + 26.0 * s, r[1] + 5.0 * s, r[2], r[3]], TXT);
                }
                _ => {}
            } }
            p.round([14.0 * s, 328.0 * s, pan.w - 14.0 * s, pan.h - 14.0 * s], 2.0 * s, [0.012, 0.431, 0.204, 1.0]);
        })?;
        self.pop_dirty = false; Ok(())
    }
    fn slide(&mut self, a: Act, x: f32) {
        let Some(b) = self.pbtns.iter().find(|b| b.a == a) else { return }; let s = self.s;
        let t = ((x - self.pop_pos().0 - b.r[0] - 8.0 * s) / (b.r[2] - b.r[0] - 16.0 * s)).clamp(0.0, 1.0); let q = &mut self.slots[self.cur];
        if a == Act::SizeBar { q.base = SIZE_MIN + (SIZE_MAX - SIZE_MIN) * t * t; } else { q.feel.contrast = (t * 20.0).round() / 20.0; }
        self.pop_dirty = true; self.bar_dirty = true; self.dirty = true;
    }
    unsafe fn message(&mut self, t: String) -> Result<()> {
        let s = self.s; let n = t.lines().count() as f32;
        let p = self.g.panel((760.0 * s).min(self.g.w as f32 - 20.0), (n * 21.0 + 44.0) * s)?; let f = self.g.font(15.0 * s, false)?;
        self.g.draw(&p, |q| { q.round([0.0, 0.0, p.w, p.h], 4.0 * s, [0.6, 0.62, 0.65, 1.0]); q.round([1.0, 1.0, p.w - 1.0, p.h - 1.0], 3.5 * s, [1.0; 4]); q.text(&t, &f, [24.0 * s, 20.0 * s, p.w - 12.0, p.h], TXT); })?;
        self.msg = Some((p, t)); self.dirty = true; Ok(())
    }

    unsafe fn act(&mut self, a: Act) -> Result<()> {
        match a {
            Act::Pen => self.tool = Tool::Pen,
            // chạm ô đang dùng lần nữa thì mở bảng chọn bút
            Act::Slot(i) => { if self.tool == Tool::Pen && self.cur == i as usize && self.ui { self.open_pop()?; } self.cur = i as usize; self.tool = Tool::Pen; }
            Act::Kind(k) => { self.slots[self.cur].feel.kind = k; save_slots(&self.slots); }
            Act::Color(c) => { self.slots[self.cur].color = c; save_slots(&self.slots); }
            Act::Dir => { let f = &mut self.slots[self.cur].feel; f.direction = !f.direction; save_slots(&self.slots); }
            Act::SizeBar | Act::ThickBar => {}
            Act::Eraser => self.tool = Tool::Eraser,
            Act::Figure => {
                if self.tool == Tool::Figure { self.fig = None; self.tool = Tool::Pen; } else {
                    self.tool = Tool::Figure;
                    if self.fig.is_none() { let c = self.world(self.g.w as f32 * 0.42, self.g.h as f32 * 0.42); self.fig = Some(Figure { o: c, r: 210.0, m: [c[0] + 560.0, c[1] + 70.0] }); }
                }
            }
            Act::Undo => { for r in self.b.undo() { self.g.invalidate(&r, self.v.zoom); } }
            Act::Redo => { for r in self.b.redo() { self.g.invalidate(&r, self.v.zoom); } }
            Act::Fill => { let y = ((self.b.bottom / 55.0).ceil() * 55.0 + 10.0).max(65.0); fill(&mut self.b, 5000, y, SLOTS[1].feel); self.grow(self.b.bottom); self.g.sync_segs(&self.b.segs)?; self.g.drop_tiles(); }
            Act::Clear => { self.b = Board::default(); self.v.page_h = PAGE_H0; self.v.oy = -self.bar.h; self.g.reload(&[])?; self.clamp_view(); }
            Act::Hide => { self.ui = !self.ui; self.pop = None; self.clamp_view(); }
            Act::Bench => self.bench_start()?,
        }
        self.gaps.clear(); self.lat.clear(); self.last_present = 0;
        self.bar_dirty = true; self.hud_dirty = true; self.pop_dirty = true; self.dirty = true; Ok(())
    }

    unsafe fn down(&mut self, i: In) -> Result<()> {
        if self.bench.is_some() { return Ok(()); }
        self.pen_seen = if !i.pen { 1.max(self.pen_seen) } else if !i.pressure { 2 } else { 3 };
        if let Some((p, _)) = &self.msg { let _ = p; self.msg = None; self.dirty = true; return Ok(()); }
        if let Some(p) = &self.pop {
            let (px, py) = self.pop_pos(); let (x, y) = (i.x - px, i.y - py);
            if x >= 0.0 && y >= 0.0 && x <= p.w && y <= p.h {
                let Some(a) = self.pbtns.iter().find(|b| x >= b.r[0] && x < b.r[2] && y >= b.r[1] && y < b.r[3]).map(|b| b.a) else { return Ok(()) };
                if matches!(a, Act::SizeBar | Act::ThickBar) { self.drag = Drag::Slider(a); self.slide(a, i.x); return Ok(()); }
                return self.act(a);
            }
            self.pop = None; self.dirty = true;
            // chạm ra bảng chỉ để đóng, không để lại chấm phấn
            if i.y > self.bar.h || self.btns.iter().any(|b| b.a == Act::Slot(self.cur as u8) && i.x >= b.r[0] && i.x <= b.r[2]) { return Ok(()); }
        }
        if self.ui {
            let (x, y) = (i.x, i.y);
            if let Some(b) = self.btns.iter().find(|b| x >= b.r[0] && x <= b.r[2] && y >= b.r[1] && y <= b.r[3]) { let a = b.a; return self.act(a); }
            if y <= self.bar.h || y >= self.g.h as f32 - self.hud.h { return Ok(()); }
        }
        let w = self.world(i.x, i.y);
        if i.erase || self.tool == Tool::Eraser { self.drag = Drag::Erase(vec![]); return self.moved(i); }
        if self.tool == Tool::Figure { if let Some(f) = &self.fig {
            if let Some((h, _)) = f.handles().iter().enumerate().map(|(k, p)| (k, (p[0] - w[0]).hypot(p[1] - w[1]))).filter(|x| x.1 * self.v.zoom < 34.0 * self.s).min_by(|a, b| a.1.total_cmp(&b.1)) { self.drag = Drag::Handle(h); return Ok(()); }
        } }
        self.drag = Drag::Ink(Builder::new(self.slots[self.cur].base, self.slots[self.cur].feel, Pt { x: w[0], y: w[1], p: i.p }), vec![], self.slots[self.cur].color);
        self.newest = i.t; self.last_present = 0; self.dirty = true; Ok(())
    }
    unsafe fn moved(&mut self, i: In) -> Result<()> {
        if let Drag::Slider(a) = self.drag { self.slide(a, i.x); return Ok(()); }
        let w = self.world(i.x, i.y); let z = self.v.zoom;
        match &mut self.drag {
            Drag::Ink(b, segs, _) => { b.push(Pt { x: w[0], y: w[1], p: i.p }, segs); self.newest = i.t; self.dirty = true; }
            Drag::Erase(gone) => { for id in self.b.hit(w[0], w[1], 12.0 * self.s / z) { let r = self.b.hide(id); self.g.invalidate(&r, z); gone.push(id); self.dirty = true; } }
            Drag::Handle(h) => { if let Some(f) = &mut self.fig { f.drag(*h, w); } self.newest = i.t; self.dirty = true; }
            _ => {}
        }
        Ok(())
    }
    unsafe fn up(&mut self) -> Result<()> {
        match std::mem::replace(&mut self.drag, Drag::None) {
            Drag::Ink(b, mut segs, c) => { segs.push(b.tail()); self.commit(c, &segs)?; }
            Drag::Erase(v) => self.b.commit_erase(v),
            Drag::Slider(_) => save_slots(&self.slots),
            _ => {}
        }
        self.hud_dirty = true; self.dirty = true; Ok(())
    }
    fn kind_now(&self) -> u8 { if self.bench.is_some() { FINE } else { self.slots[self.cur].feel.kind } }
    unsafe fn commit(&mut self, c: u8, segs: &[Seg]) -> Result<()> {
        let id = self.b.add(c, self.kind_now(), segs); self.g.commit(&self.b, id, &self.v)?;
        if self.bench.is_none() { let y = self.b.strokes[id as usize].bbox.y1; self.grow(y); }
        Ok(())
    }
    unsafe fn event(&mut self, e: Ev) -> Result<()> {
        match e {
            Ev::Down(i) => { if !matches!(self.drag, Drag::None) { self.up()?; } self.down(i)? }
            Ev::Move(i) => self.moved(i)?,
            Ev::Up => self.up()?,
            Ev::MidDown(x, y) => { self.up()?; self.drag = Drag::Pan(x, y); }
            Ev::MidMove(x, y) => if let Drag::Pan(a, b) = self.drag { self.v.ox += a - x; self.v.oy += b - y; self.drag = Drag::Pan(x, y); self.clamp_view(); },
            Ev::MidUp => self.drag = Drag::None,
            Ev::Wheel(d, ctrl, x, y) if self.bench.is_none() => {
                if ctrl { let p = self.world(x, y); self.v.zoom = (self.v.zoom * 1.1f32.powf(d)).clamp(0.2, 4.0); self.v.ox = p[0] * self.v.zoom - x; self.v.oy = p[1] * self.v.zoom - y; } else { self.v.oy -= d * 120.0 * self.s; }
                self.clamp_view();
            }
            Ev::Key(k, ctrl) => {
                if self.bench.is_some() { if k == VK_ESCAPE.0 { self.bench_end(true)?; } return Ok(()); }
                let a = match (k as u8, ctrl) { (b'Z', true) => Some(Act::Undo), (b'Y', true) => Some(Act::Redo), (b'I', false) => Some(Act::Pen), (b'E', false) => Some(Act::Eraser), (b'1'..=b'9', false) => Some(Act::Slot(k as u8 - b'1')), (b'0', false) => Some(Act::Slot(9)), (0x09, _) => Some(Act::Hide), _ => None };
                if let Some(a) = a { return self.act(a); }
                match VIRTUAL_KEY(k) {
                    VK_NEXT => { self.v.oy += self.g.h as f32 * 0.85; self.clamp_view(); }
                    VK_PRIOR => { self.v.oy -= self.g.h as f32 * 0.85; self.clamp_view(); }
                    VK_HOME => { self.v.oy = -self.bar.h; self.clamp_view(); }
                    VK_F11 => toggle_full(self.hwnd),
                    VK_ESCAPE => { self.msg = None; self.pop = None; self.dirty = true; }
                    _ if ctrl && k == b'0' as u16 => self.fit(),
                    _ => {}
                }
            }
            Ev::Size => {
                let mut r = RECT::default(); GetClientRect(self.hwnd, &mut r)?;
                if r.right > 0 && r.bottom > 0 && (r.right, r.bottom) != (self.g.w, self.g.h) {
                    let c = self.v.oy / self.v.zoom; self.s = GetDpiForWindow(self.hwnd).max(96) as f32 / 96.0;
                    self.g.resize(r.right, r.bottom)?; self.pop = None; self.fit(); self.v.oy = c * self.v.zoom; self.clamp_view(); self.layout()?; self.hz = refresh(self.hwnd);
                }
            }
            Ev::Paint => self.dirty = true,
            _ => {}
        }
        Ok(())
    }

    // ---- tự đo: viết giả lập trên bảng trống rồi trên bảng 5.000 nét ----
    unsafe fn bench_start(&mut self) -> Result<()> {
        self.drag = Drag::None; self.msg = None; self.pop = None;
        let saved = std::mem::take(&mut self.b); let sv = self.v;
        self.v.page_h = PAGE_H0; self.v.oy = 0.0; self.fit(); self.g.reload(&[])?;
        self.bench = Some(Bench { step: 0, start: qpc(), res: vec![], saved, saved_view: sv, pen: 0, last: 0 }); Ok(())
    }
    unsafe fn bench_end(&mut self, cancel: bool) -> Result<()> {
        let b = self.bench.take().unwrap(); let (ram_full, ws) = memory(); let (gpu, vram) = self.g.info();
        self.drag = Drag::None; self.b = b.saved; self.v = b.saved_view; self.g.reload(&self.b.segs)?; self.clamp_view();
        self.bar_dirty = true; self.hud_dirty = true; self.gaps.clear(); self.lat.clear();
        if cancel { return Ok(()); }
        let per = 1000.0 / self.hz; let mut t = String::from("KẾT QUẢ TỰ ĐO (bút giả lập, 240 điểm/giây)\n");
        let _ = writeln!(t, "Màn {}×{} ở {:.0} Hz, card {}\n", self.g.w, self.g.h, self.hz, gpu);
        for p in &b.res {
            let miss = 100.0 * p.gaps.iter().filter(|g| **g > per * 1.5).count() as f32 / p.gaps.len().max(1) as f32;
            let _ = writeln!(t, "{}\n    95% khung dưới {:.1} ms, chậm nhất {:.1} ms, trễ nhịp {:.1}%, app tính {:.2} ms/khung", p.name, percentile(&p.gaps, 0.95), percentile(&p.gaps, 1.0), miss, percentile(&p.work, 0.95));
        }
        let w = b.res.iter().map(|p| percentile(&p.gaps, 0.95)).fold(0.0, f32::max);
        let _ = writeln!(t, "\nRAM với 5.000 nét: {}{ws:.0} MB tổng.  Bộ nhớ card: {:.0} MB", if ram_full > 0.0 { format!("{ram_full:.0} MB riêng, ") } else { String::new() }, vram as f64 / 1048576.0);
        let _ = writeln!(t, "{}", if w < 16.7 { "ĐẠT mức 16,7 ms." } else { "CHƯA ĐẠT mức 16,7 ms." });
        let dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_default();
        let saved = [dir, std::env::temp_dir()].iter().map(|d| d.join("ket-qua-do.txt")).find(|p| std::fs::write(p, t.replace('\n', "\r\n")).is_ok());
        if let Some(p) = saved { let _ = writeln!(t, "\nĐã lưu: {}", p.display()); }
        t.push_str("Chạm để đóng."); self.message(t)
    }
    unsafe fn bench_tick(&mut self) -> Result<()> {
        const NAMES: [&str; 4] = ["Bảng trống", "5.000 nét, viết ở đầu trang", "5.000 nét, viết ở cuối trang", "5.000 nét, cuộn từ cuối lên đầu"];
        let now = qpc(); let mut b = self.bench.take().unwrap(); let t = self.ms(b.start, now) / 1000.0; let dur = 3.5;
        if t > dur {
            if matches!(self.drag, Drag::Ink(..)) { self.up()?; }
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
                    if k == 0 { if matches!(self.drag, Drag::Ink(..)) { self.up()?; } }
                    let (cx, cy) = (self.g.w as f32 * (0.12 + 0.12 * (n % 6) as f32), self.g.h as f32 * 0.5);
                    let a = k as f32 * 0.22; let q = self.world(cx + k as f32 * 1.6 * self.v.zoom, cy + a.sin() * 46.0 * self.v.zoom);
                    let pt = Pt { x: q[0], y: q[1], p: 0.5 + 0.35 * a.cos() };
                    match &mut self.drag { Drag::Ink(bd, s, _) => bd.push(pt, s), _ => self.drag = Drag::Ink(Builder::new(SLOTS[1].base, SLOTS[1].feel, pt), vec![], [WHITE, YELLOW, CYAN][n % 3]) }
                    b.pen += 1;
                }
            }
        }
        self.bench = Some(b); self.dirty = true; Ok(())
    }

    unsafe fn render(&mut self) -> Result<()> {
        let t0 = qpc();
        if self.bench.is_some() { self.bench_tick()?; }
        if self.pop_dirty { self.draw_pop()?; }
        if self.hud_dirty && self.ms(self.hud_t, t0) < 240.0 && self.hud_t != 0 && !matches!(self.drag, Drag::None) { /* chờ nhịp sau */ } else { self.draw_ui()?; if !self.hud_dirty { self.hud_t = t0; } }
        let writing = !matches!(self.drag, Drag::None);
        if let Some(f) = &self.fig { f.build(&mut self.fw, &mut self.fy); }
        let figs: Vec<(&[Seg], u8, u8)> = if self.fig.is_some() && self.bench.is_none() { vec![(&self.fw, WHITE, FINE), (&self.fy, YELLOW, FINE)] } else { vec![] };
        let wet = match &self.drag { Drag::Ink(b, s, c) => Some((&s[..], b.tail(), *c, self.kind_now())), _ => None };
        let mut ps: Vec<(&Panel, f32, f32)> = vec![];
        if self.ui && self.bench.is_none() { ps.push((&self.bar, 0.0, 0.0)); ps.push((&self.hud, 0.0, self.g.h as f32 - self.hud.h)); }
        let mut smp = vec![];
        if let Some(p) = &self.pop {
            let (x, y) = self.pop_pos(); let s = self.s; ps.push((p, x, y)); let q = self.slots[self.cur];
            for k in 0..5u8 { let mut t = q; t.feel.kind = k; t.base = if k == MARKER { 7.0 } else { 3.2 }; let x0 = x + (24.0 + 76.0 * k as f32) * s; smp.push((sample(&t, x0, x0 + 50.0 * s, y + 34.0 * s, 9.0 * s, s), q.color, k)); }
            smp.push((sample(&q, x + 44.0 * s, x + 358.0 * s, y + 361.0 * s, 13.0 * s, self.v.zoom), q.color, q.feel.kind));
        }
        if let Some((p, _)) = &self.msg { ps.push((p, ((self.g.w as f32 - p.w) / 2.0).floor(), ((self.g.h as f32 - p.h) / 2.0).floor())); }
        self.more = self.g.frame(&self.b, &self.v, wet, &figs, &ps, &smp, !writing && self.bench.is_none())?;
        let t1 = qpc(); self.g.present()?; let t2 = qpc();
        let work = self.ms(t0, t1); self.dirty = self.more || self.bench.is_some();
        let gap = if self.last_present != 0 { Some(self.ms(self.last_present, t2)) } else { None };
        self.last_present = t2;
        if let Some(b) = &mut self.bench {
            if let Some(p) = b.res.get_mut(b.step) { if b.last != 0 { if let Some(g) = gap { p.gaps.push(g); p.work.push(work); } } b.last = t2; }
        } else if writing {
            // khoảng nghỉ tay dài không phải là khung bị trễ
            if let Some(g) = gap { if g < 100.0 { push_cap(&mut self.gaps, g); push_cap(&mut self.work, work); } }
            if self.newest != 0 { let l = self.ms(self.newest, t2); if l < 1000.0 { push_cap(&mut self.lat, l); } self.newest = 0; }
            self.hud_dirty = true;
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

pub unsafe fn run() -> Result<()> {
    let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let inst: HINSTANCE = GetModuleHandleW(None)?.into();
    let wc = WNDCLASSW { lpfnWndProc: Some(wndproc), hInstance: inst, hCursor: LoadCursorW(None, IDC_CROSS)?, lpszClassName: w!("BangPhan"), ..Default::default() };
    RegisterClassW(&wc);
    let hwnd = CreateWindowExW(WINDOW_EX_STYLE(0), w!("BangPhan"), w!("Bảng phấn, trang thử (không lưu bài)"), WS_OVERLAPPEDWINDOW, CW_USEDEFAULT, CW_USEDEFAULT, 1280, 800, None, None, Some(inst), None)?;
    // Wine (chỉ dùng để thử trên Linux) chưa có hàm này
    let wine = windows::Win32::System::LibraryLoader::GetProcAddress(GetModuleHandleW(w!("ntdll.dll"))?, windows::core::s!("wine_get_version")).is_some();
    if !wine { for f in [FEEDBACK_PEN_BARRELVISUALIZATION, FEEDBACK_PEN_TAP, FEEDBACK_PEN_DOUBLETAP, FEEDBACK_PEN_PRESSANDHOLD, FEEDBACK_PEN_RIGHTTAP] {
        let off = windows::core::BOOL(0); let _ = SetWindowFeedbackSetting(hwnd, f, 0, 4, Some(&off as *const _ as _));
    } }
    let _ = ShowWindow(hwnd, SW_SHOWMAXIMIZED);
    let mut r = RECT::default(); GetClientRect(hwnd, &mut r)?;
    let g = Gpu::new(hwnd, r.right.max(64), r.bottom.max(64))?;
    let (bar, hud) = (g.panel(8.0, 8.0)?, g.panel(8.0, 8.0)?);
    let mut fr = 0; let _ = QueryPerformanceFrequency(&mut fr);
    let mut a = App {
        hwnd, g, b: Board::default(), v: View { ox: 0.0, oy: 0.0, zoom: 1.0, page_h: PAGE_H0 }, freq: fr as f64, hz: refresh(hwnd), s: GetDpiForWindow(hwnd).max(96) as f32 / 96.0,
        tool: Tool::Pen, slots: load_slots(), cur: 1, pop: None, pbtns: vec![], pop_dirty: false, drag: Drag::None, fig: None, fw: vec![], fy: vec![],
        btns: vec![], seps: vec![], bar, hud, msg: None, ui: true, bar_dirty: true, hud_dirty: true, hud_t: 0, dirty: true, more: false, bench: None, gaps: vec![], lat: vec![], work: vec![], last_present: 0, newest: 0, pen_seen: 0,
    };
    a.fit(); a.layout()?; a.v.oy = -a.bar.h; a.clamp_view();
    if std::env::args().any(|x| x == "--do") { a.bench_start()?; }
    let mut ready = a.g.wait.is_invalid();
    loop {
        // không có việc thì ngủ hẳn, CPU về 0
        if !(a.dirty && ready) {
            let hs = [a.g.wait]; let hs: &[HANDLE] = if ready { &[] } else { &hs };
            if MsgWaitForMultipleObjectsEx(Some(hs), u32::MAX, QS_ALLINPUT, MWMO_INPUTAVAILABLE) == WAIT_OBJECT_0 && !ready { ready = true; }
        }
        let mut m = MSG::default();
        while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
            if m.message == WM_QUIT { return Ok(()); }
            let _ = TranslateMessage(&m); DispatchMessageW(&m);
        }
        let evs = EV.with(|q| std::mem::take(&mut *q.borrow_mut()));
        for e in evs { a.event(e)?; }
        if a.dirty && ready { if IsIconic(hwnd).as_bool() { a.dirty = false; continue; } a.render()?; ready = a.g.wait.is_invalid(); }
    }
}
