//! File bài giảng: một nhật ký chỉ ghi thêm. Mỗi việc là một bản ghi có mã kiểm tra, nên app bị tắt ngang
//! lúc nào thì mở lại vẫn còn mọi bản ghi đã nằm trọn trong file.
use std::sync::Arc;
use crate::{geo::*, *};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const MAGIC: &[u8; 8] = b"BPHAN01\n";

/// Một trang: `uid` không đổi suốt đời bài, thứ tự trang nằm trong `Lesson::order`.
pub struct Lesson { pub pages: Vec<(u32, Board)>, pub images: Vec<Arc<Vec<u8>>>, pub next_uid: u32, /// số ảnh đã nằm trong file
    pub saved: usize, pub order_dirty: bool, /// giữa file có chỗ hỏng đã phải nhảy qua
    pub hurt: bool }
impl Default for Lesson { fn default() -> Self { Lesson { pages: vec![(0, Board::default())], images: vec![], next_uid: 1, saved: 0, order_dirty: false, hurt: false } } }

#[derive(Default)]
struct W(Vec<u8>);
impl W {
    fn u8(&mut self, v: u8) { self.0.push(v); } fn u32(&mut self, v: u32) { self.0.extend(v.to_le_bytes()); } 
    /// Số hỏng (vô cực, không xác định) mà lọt vào file thì cả bản ghi không đọc lại được, nên thay bằng 0.
    fn f(&mut self, v: f32) { self.0.extend(if v.is_finite() { v } else { 0.0 }.to_le_bytes()); }
}
struct Rd<'a>(&'a [u8]);
impl Rd<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> { if self.0.len() < n { return None; } let (a, b) = self.0.split_at(n); self.0 = b; Some(a) }
    fn u8(&mut self) -> Option<u8> { Some(self.take(1)?[0]) } fn u32(&mut self) -> Option<u32> { Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?)) }
    fn f(&mut self) -> Option<f32> { let v = f32::from_le_bytes(self.take(4)?.try_into().ok()?); if v.is_finite() { Some(v) } else { None } }
}
pub fn crc(d: &[u8]) -> u32 {
    static T: std::sync::OnceLock<[u32; 256]> = std::sync::OnceLock::new();
    let t = T.get_or_init(|| std::array::from_fn(|i| (0..8).fold(i as u32, |c, _| if c & 1 != 0 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 })));
    !d.iter().fold(!0u32, |c, b| t[((c ^ *b as u32) & 255) as usize] ^ (c >> 8))
}
fn frame(out: &mut Vec<u8>, body: &[u8]) { out.extend((body.len() as u32).to_le_bytes()); out.extend(crc(body).to_le_bytes()); out.extend(body); }

const PAGES: u8 = 1; const ITEM: u8 = 2; const VIS: u8 = 3; const GEO: u8 = 4; const IMG: u8 = 5;

fn item(b: &Board, uid: u32, id: u32, as_id: u32) -> Vec<u8> {
    let s = &b.strokes[id as usize]; let mut w = W::default(); w.u8(ITEM); w.u32(uid); w.u32(as_id); w.u8(s.color); w.u8(s.kind); w.u32(s.img);
    if s.img != NONE { for v in [s.bbox.x0, s.bbox.y0, s.bbox.x1, s.bbox.y1] { w.f(v); } }
    let v = &b.segs[s.first as usize..(s.first + s.count) as usize]; w.u32(v.len() as u32); let mut last: Option<&Seg> = None;
    // đoạn nối liền đoạn trước thì chỉ ghi đầu cuối
    for g in v { let j = last.is_some_and(|l| l.b == g.a && l.r[1] == g.r[0] && l.d[1] == g.d[0]); w.u8(j as u8); if !j { w.f(g.a[0]); w.f(g.a[1]); w.f(g.r[0]); w.f(g.d[0]); } w.f(g.b[0]); w.f(g.b[1]); w.f(g.r[1]); w.f(g.d[1]); last = Some(g); }
    w.0
}
fn geo(g: &Geo, uid: u32, map: impl Fn(u32) -> u32) -> Vec<u8> {
    let mut w = W::default(); w.u8(GEO); w.u32(uid); w.u32(g.n.len() as u32);
    for n in &g.n { w.u8(n.k as u8); for i in n.i { w.u32(i); } w.f(n.f[0]); w.f(n.f[1]); w.u8(n.pen.color); w.f(n.pen.base); w.f(n.pen.feel.contrast); w.u8(n.pen.feel.direction as u8); w.u8(n.pen.feel.kind); w.u8(n.line); w.u8(n.name); w.u8(n.vis as u8); w.u32(if n.item == NONE { NONE } else { map(n.item) }); }
    if !g.tx.is_empty() { w.u32(g.tx.len() as u32); for t in &g.tx { w.u32(t.len() as u32); w.0.extend(t.as_bytes()); } }
    w.0
}
fn read_geo(r: &mut Rd) -> Option<Geo> {
    let n = r.u32()?; let mut g = Geo::default();
    for me in 0..n {
        let k = K::from_code(r.u8()?)?; let i = [r.u32()?, r.u32()?, r.u32()?, r.u32()?]; let f = [r.f()?, r.f()?]; let color = r.u8()?; let base = r.f()?; let feel = Feel { contrast: r.f()?, direction: r.u8()? != 0, kind: r.u8()? };
        let nd = Node { k, i, f, pen: Pen { color, base, feel }, line: r.u8()?, name: r.u8()?, vis: r.u8()? != 0, item: r.u32()? };
        if Geo::deps(&nd).iter().any(|d| *d >= me) || mau_so(color) >= 30 || feel.kind > 4 { return None; } g.n.push(nd);
    }
    // bản cũ không có bảng công thức
    if let Some(n) = r.u32() { for _ in 0..n { let k = r.u32()?; let mut t = vec![]; for _ in 0..k { t.push(r.u8()?); } g.tx.push(String::from_utf8(t).ok()?); } }
    Some(g)
}
impl Lesson {
    pub fn page_list(&self) -> Vec<u8> { let mut w = W::default(); w.u8(PAGES); w.u32(self.pages.len() as u32); for p in &self.pages { w.u32(p.0); } let mut o = vec![]; frame(&mut o, &w.0); o }
    pub fn image_rec(&self, i: usize) -> Vec<u8> { let mut b = vec![IMG]; b.extend(self.images[i].iter()); let mut o = vec![]; frame(&mut o, &b); o }
    /// Phần đầu của file mới; nội dung các trang ghi nối sau bằng `drain`.
    pub fn header(&self) -> Vec<u8> { let mut o = MAGIC.to_vec(); for i in 0..self.images.len() { o.extend(self.image_rec(i)); } o.extend(self.page_list()); o }
    /// Lấy ra những gì trang `p` vừa thay đổi, sẵn để ghi thêm vào file.
    pub fn drain(&mut self, p: usize) -> Vec<u8> {
        let (uid, b) = &mut self.pages[p]; let uid = *uid; let log = std::mem::take(&mut b.log); let mut o = vec![]; let last_geo = log.iter().rposition(|l| *l == Log::Geo);
        for (k, l) in log.iter().enumerate() { match *l {
            Log::Item(i) => frame(&mut o, &item(b, uid, i, i)),
            Log::Vis(i, on) => { let mut w = W::default(); w.u8(VIS); w.u32(uid); w.u32(i); w.u8(on as u8); frame(&mut o, &w.0); }
            Log::Geo => if Some(k) == last_geo { frame(&mut o, &geo(&b.geo, uid, |x| x)); },
        } }
        o
    }
    /// Toàn bộ bài, bỏ phần đã xóa. Dùng khi lưu thành file khác hoặc dọn file.
    pub fn full(&self) -> Vec<u8> {
        let mut o = MAGIC.to_vec(); for i in 0..self.images.len() { o.extend(self.image_rec(i)); } o.extend(self.page_list());
        for (uid, b) in &self.pages {
            let mut map = vec![NONE; b.strokes.len()]; let mut n = 0;
            for (i, s) in b.strokes.iter().enumerate() { if s.alive { map[i] = n; frame(&mut o, &item(b, *uid, i as u32, n)); n += 1; } }
            if !b.geo.n.is_empty() { frame(&mut o, &geo(&b.geo, *uid, |x| map[x as usize])); }
        }
        o
    }
    /// Đọc bài. Trả về cả số byte lành: phần đuôi ghi dở bị bỏ qua. Số cuối là tỉ lệ đã chết trong file.
    pub fn parse(d: &[u8]) -> Option<(Lesson, usize, f32)> {
        if d.len() < 8 || &d[..8] != MAGIC { return None; }
        let mut l = Lesson { pages: vec![], images: vec![], next_uid: 0, saved: 0, order_dirty: false, hurt: false }; let mut store: std::collections::HashMap<u32, Board> = Default::default(); let mut order = vec![0u32]; let mut at = 8;
        // bản ghi hỏng giữa file: nhảy tới bản ghi lành kế tiếp, chỉ mất đúng chỗ hỏng
        let mut from = at; let mut budget = 400_000_000usize;
        while d.len() - from >= 8 {
            let n = u32::from_le_bytes(d[from..from + 4].try_into().unwrap()) as usize; let c = u32::from_le_bytes(d[from + 4..from + 8].try_into().unwrap()); let lost = from > at;
            let fits = n != 0 && n <= d.len() - from - 8 && (!lost || (n >= 9 || d[from + 8] == IMG) && (1..=IMG).contains(&d[from + 8]) && n <= budget);
            if lost && fits { budget -= n; }
            if !fits || crc(&d[from + 8..from + 8 + n]) != c { from += 1; if budget == 0 { break; } continue; }
            if Self::rec(&d[from + 8..from + 8 + n], &mut l, &mut store, &mut order).is_none() || lost { l.hurt = true; } from += 8 + n; at = from;
        }
        let (mut dead, mut all) = (0usize, 0usize); for b in store.values() { all += b.strokes.len(); dead += b.strokes.len() - b.alive; }
        l.next_uid = store.keys().chain(&order).max().map_or(0, |m| m + 1); if order.is_empty() { order.push(l.next_uid); l.next_uid += 1; }
        for u in order { let mut b = store.remove(&u).unwrap_or_default(); b.log.clear(); l.pages.push((u, b)); }
        for b in store.values() { dead += b.alive; }
        Some((l, at, if all == 0 { 0.0 } else { dead as f32 / all as f32 }))
    }
    fn rec(d: &[u8], l: &mut Lesson, st: &mut std::collections::HashMap<u32, Board>, order: &mut Vec<u32>) -> Option<()> {
        let mut r = Rd(d);
        match r.u8()? {
            PAGES => { let n = r.u32()?; let mut v = vec![]; for _ in 0..n { v.push(r.u32()?); } *order = v; }
            ITEM => {
                let b = st.entry(r.u32()?).or_default(); let id = r.u32()?; if (id as usize) < b.strokes.len() || id as usize > b.strokes.len() + 1_000_000 { return None; } while b.strokes.len() < id as usize { let k = b.put(0, 0, &[], None); b.hide(k); } let (c, k, img) = (r.u8()?, r.u8()?, r.u32()?); if mau_so(c) >= 30 { return None; }
                let im = if img != NONE { if img as usize >= l.images.len() { return None; } Some((img, Rect { x0: r.f()?, y0: r.f()?, x1: r.f()?, y1: r.f()? })) } else { None };
                let n = r.u32()?; let mut v: Vec<Seg> = Vec::with_capacity(n.min(1 << 20) as usize);
                for _ in 0..n { let (a, ra, da) = if r.u8()? != 0 { let q = v.last()?; (q.b, q.r[1], q.d[1]) } else { let a = [r.f()?, r.f()?]; (a, r.f()?, r.f()?) }; let e = [r.f()?, r.f()?]; v.push(Seg { a, b: e, r: [ra, r.f()?], d: [da, r.f()?] }); }
                b.put(c, k, &v, im);
            }
            VIS => { let b = st.entry(r.u32()?).or_default(); let id = r.u32()?; if id as usize >= b.strokes.len() { return None; } if r.u8()? != 0 { b.show(id); } else { b.hide(id); } }
            GEO => { let b = st.entry(r.u32()?).or_default(); let g = read_geo(&mut r)?; if g.n.iter().any(|n| n.item != NONE && n.item as usize >= b.strokes.len()) { return None; } b.geo = Rc::new(g); }
            IMG => l.images.push(Arc::new(r.0.to_vec())),
            _ => {} // loại mới của bản sau: bỏ qua
        }
        Some(())
    }
    pub fn open(p: &Path) -> std::io::Result<(Lesson, usize, f32)> {
        let mut d = vec![]; std::fs::File::open(p)?.read_to_end(&mut d)?; Self::parse(&d).ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "Không phải file bài của Bảng phấn"))
    }
}
/// Ghi cả file qua một file tạm rồi mới đổi tên, để không bao giờ có file nửa chừng.
pub fn write_all(p: &Path, d: &[u8]) -> std::io::Result<()> {
    let t = p.with_extension("tam"); { let mut f = std::fs::File::create(&t)?; f.write_all(d)?; f.sync_all()?; } std::fs::rename(&t, p)
}

/// Luồng ghi riêng: tay viết không bao giờ phải chờ ổ đĩa.
pub struct Saver { tx: Option<std::sync::mpsc::Sender<Vec<u8>>>, h: Option<std::thread::JoinHandle<()>>, pub err: std::sync::Arc<std::sync::Mutex<Option<String>>>, pub path: PathBuf }
/// Mở file để ghi, không cho cửa sổ khác cùng ghi: hai bên cùng ghi thì hỏng bài.
fn khoa(p: &Path) -> std::io::Result<std::fs::File> {
    let mut o = std::fs::OpenOptions::new(); o.write(true);
    #[cfg(windows)] { use std::os::windows::fs::OpenOptionsExt; o.share_mode(1); } // chỉ cho đọc chung
    let mut n = 0; loop { match o.open(p) {
        // app cũ vừa hỏng có thể chưa kịp nhả file
        Err(e) if e.raw_os_error() == Some(32) && cfg!(windows) => { n += 1; if n > 10 { return Err(std::io::Error::other("Bài đang mở ở cửa sổ khác")); } std::thread::sleep(std::time::Duration::from_millis(200)); }
        r => return r } }
}
impl Saver {
    /// `keep`: số byte lành của file có sẵn, phần sau đó bị cắt bỏ trước khi ghi tiếp.
    pub fn new(path: PathBuf, keep: u64) -> std::io::Result<Saver> {
        use std::io::{Seek, SeekFrom}; let mut f = khoa(&path)?; f.set_len(keep)?; f.seek(SeekFrom::End(0))?;
        let (tx, rx) = std::sync::mpsc::channel::<Vec<u8>>(); let err = std::sync::Arc::new(std::sync::Mutex::new(None)); let e = err.clone();
        let h = std::thread::spawn(move || while let Ok(mut b) = rx.recv() {
            while let Ok(m) = rx.try_recv() { b.extend(m); }
            // ghi hỏng thì thử lại, vì mất một bản ghi là mất cả phần sau
            loop { let at = f.stream_position().unwrap_or(0); match f.write_all(&b).and_then(|_| f.sync_data()) { Ok(()) => { *e.lock().unwrap() = None; break; } Err(x) => { *e.lock().unwrap() = Some(x.to_string()); let _ = f.set_len(at); let _ = f.seek(SeekFrom::Start(at)); std::thread::sleep(std::time::Duration::from_millis(800)); if e.lock().unwrap().as_deref() == Some("bỏ") { return; } } } }
        });
        Ok(Saver { tx: Some(tx), h: Some(h), err, path })
    }
    pub fn write(&self, b: Vec<u8>) { if !b.is_empty() { if let Some(t) = &self.tx { let _ = t.send(b); } } }
    /// Chờ ghi xong, tối đa vài giây khi ổ đĩa lỗi.
    pub fn finish(&mut self) -> bool { self.tx = None; let Some(h) = self.h.take() else { return true }; for _ in 0..500 { if h.is_finished() { let _ = h.join(); return true; } std::thread::sleep(std::time::Duration::from_millis(10)); } false }
}
impl Drop for Saver { fn drop(&mut self) { self.finish(); } }

#[cfg(test)]
mod tests {
    use super::*;
    const F: Feel = Feel { contrast: 0.6, direction: false, kind: 0 };
    fn scene(l: &mut Lesson) -> Vec<u8> {
        let mut out = l.full(); for p in &mut l.pages { p.1.log.clear(); }
        l.images.push(Arc::new(vec![1, 2, 3])); out.extend(l.image_rec(0)); let b = &mut l.pages[0].1; let i = b.put(0, IMAGE, &[], Some((0, Rect { x0: 5.0, y0: 5.0, x1: 90.0, y1: 60.0 }))); b.push_op(Op { on: vec![i], ..Default::default() });
        fill(b, 60, 100.0, F); let mut g = Geo::default(); make(&mut g, T::Iso, Snap::New(K::Free, [0; 4], [50.0, 700.0]), Snap::New(K::Free, [0; 4], [400.0, 700.0]), 1, Pen { color: 19, base: 4.0, feel: F }); b.set_geo(g, &[], Op::default());
        out.extend(l.drain(0)); let b = &mut l.pages[0].1; b.delete(&[5, 6]); b.undo(); b.delete(&[9]); let mut g = (*b.geo).clone(); let r = g.drag(0, [20.0, 650.0], [0.0; 2]); let d = g.affected(&r); b.set_geo(g, &d, Op::default()); out.extend(l.drain(0));
        l.pages.push((1, Board::default())); l.next_uid = 2; out.extend(l.page_list()); l.pages[1].1.add(3, 2, &[Seg { a: [1.0, 2.0], b: [3.0, 4.0], r: [1.0; 2], d: [1.0; 2] }]); out.extend(l.drain(1)); out
    }
    #[test] fn formulas_survive_saving() { let mut l = Lesson::default(); let b = &mut l.pages[0].1; let pen = Pen { color: 1, base: 3.0, feel: F }; let mut g = Geo::default(); let ax = axes_at(&mut g, Snap::New(K::Free, [0; 4], [800.0, 800.0]), [-300.0, -300.0], [300.0, 300.0], 55.0, [1.0, 1.0], pen); g.func(ax, "y = √(x+1) [0; 2π]", 1, pen).unwrap(); b.set_geo(g, &[], Op::default());
        let (q, _, dead) = Lesson::parse(&l.full()).unwrap(); assert_eq!(dead, 0.0); assert_eq!(q.pages[0].1.geo.tx, ["y = √(x+1) [0; 2π]"]); assert_eq!(q.pages[0].1.geo.n.len(), l.pages[0].1.geo.n.len()); }
    fn look(l: &Lesson) -> Vec<(u32, Vec<(u8, u8, u32, Vec<Seg>)>, Vec<[f32; 2]>)> { l.pages.iter().map(|(u, b)| (*u, b.strokes.iter().filter(|s| s.alive).map(|s| (s.color, s.kind, s.img, b.segs[s.first as usize..(s.first + s.count) as usize].to_vec())).collect(), b.geo.eval())).collect() }
    #[test] fn journal_and_full_save_give_the_same_lesson() {
        let mut l = Lesson::default(); let j = scene(&mut l); let (a, n, _) = Lesson::parse(&j).unwrap(); assert_eq!(n, j.len()); assert_eq!(look(&a), look(&l)); assert_eq!(a.images, l.images); assert_eq!(a.next_uid, 2);
        let (b, _, dead) = Lesson::parse(&l.full()).unwrap(); assert_eq!(look(&b), look(&l)); assert_eq!(dead, 0.0); for n in &b.pages[0].1.geo.n { if n.vis && n.item != NONE { assert!(b.pages[0].1.strokes[n.item as usize].alive); } }
    }
    #[test] fn cut_anywhere_still_opens() {
        let mut l = Lesson::default(); let j = scene(&mut l); let mut last = 0; for n in (8..j.len()).step_by(37) { let (a, ok, _) = Lesson::parse(&j[..n]).unwrap(); assert!(ok <= n); let c: usize = a.pages.iter().map(|p| p.1.strokes.len()).sum(); assert!(c >= last || a.pages.len() > 1); last = c; }
        let mut bad = j.clone(); let m = bad.len() / 2; bad[m] ^= 0x55; let q = Lesson::parse(&bad).unwrap(); assert!(q.0.hurt || q.1 < j.len()); assert!(Lesson::parse(b"xin chao cac ban").is_none());
    }
    #[test] fn damage_in_the_middle_loses_only_that_part() {
        let mut l = Lesson::default(); let _ = scene(&mut l); let full = l.full(); let n = look(&Lesson::parse(&full).unwrap().0).iter().map(|p| p.1.len()).sum::<usize>();
        for at in (full.len() / 3..full.len() * 2 / 3).step_by(97) { let mut d = full.clone(); d[at] ^= 0x55; let (q, ok, _) = Lesson::parse(&d).unwrap(); assert!(q.hurt); assert_eq!(ok, d.len()); let m = look(&q).iter().map(|p| p.1.len()).sum::<usize>(); assert!(m + 1 >= n, "{m} {n}"); let again = Lesson::parse(&q.full()).unwrap().0; assert!(!again.hurt); assert_eq!(look(&again), look(&q)); }
    }
    #[test] fn random_construction_never_breaks_the_file() {
        use crate::khong_gian::*; const ALL: [T; 50] = [T::Seg, T::Circle, T::Tri, T::Iso, T::Equi, T::RightTri, T::Square, T::Rect, T::Rhomb, T::Para, T::Trap, T::Hexa, T::Circle3, T::Tangent, T::Perp, T::Parallel, T::Mid, T::Alt, T::Med, T::Bis, T::InC, T::OutC, T::MarkR, T::MarkA, T::MarkE, T::Axes, T::Half, T::Dot, T::Pyr3, T::Pyr4, T::Pyr3P, T::Pyr4P, T::Tetra, T::Prism, T::Box, T::Cube, T::Cone, T::Cyl, T::Ball, T::Cut, T::Drop, T::Flip, T::Cut, T::Cut, T::Dot, T::Seg, T::Perp, T::Plane, T::Plane, T::Plane];
        let pen = Pen { color: 1, base: 2.0, feel: Feel { contrast: 0.2, direction: false, kind: 0 } }; let mut x = 77u64; let mut r = |n: u32| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 20) as u32 % n };
        for _ in 0..60 {
            let mut l = Lesson::default(); let b = &mut l.pages[0].1; let mut got = vec![]; let mut p = |r: &mut dyn FnMut(u32) -> u32, g: &Geo| -> [f32; 2] { let q = g.eval(); if !q.is_empty() && r(3) > 0 { let k = q[r(q.len() as u32) as usize]; if k[0].is_finite() { return [k[0] + r(9) as f32 - 4.0, k[1] + r(9) as f32 - 4.0]; } } [r(2400) as f32, r(1800) as f32] };
            for _ in 0..40 {
                let mut g = (*b.geo).clone(); let old = g.clone(); let t = ALL[r(ALL.len() as u32) as usize]; let (u, w) = (p(&mut r, &g), p(&mut r, &g));
                match r(10) { 0 => { if b.undo().is_empty() { b.redo(); } got.clear(); continue; } 1 => { let v: Vec<u32> = (0..b.strokes.len() as u32).filter(|i| b.strokes[*i as usize].alive).collect(); if !v.is_empty() { let i = v[r(v.len() as u32) as usize]; b.delete(&[i]); } got.clear(); continue; }
                    2 | 3 if !g.n.is_empty() => { let id = r(g.n.len() as u32); if g.n[id as usize].k.is_point() || g.n[id as usize].k == K::Base { let s = g.drag(id, u, [w[0] - 900.0, w[1] - 700.0]); let d = g.affected(&s); b.set_geo(g, &d, Op::default()); } continue; }
                    4 => { let v: Vec<u32> = (0..b.strokes.len() as u32).filter(|i| b.strokes[*i as usize].alive).collect(); if !v.is_empty() { let i = v[r(v.len() as u32) as usize]; b.transform(&[i], Xf { k: 0.7 + r(8) as f32 * 0.1, d: [3.0, -5.0] }, false, None); } got.clear(); continue; } _ => {} }
                if t.drags() { got.clear(); let q = g.eval(); let f = |s: [f32; 2]| if t == T::Half { g.grid_snap(&q, s) } else { Some(g.snap(&q, s, 18.0)) }; let (Some(a), Some(c)) = (f(u), f(w)) else { continue }; make(&mut g, t, a, c, 0, pen); if t == T::Half { if let Some(h) = g.n.iter().position(|n| n.k == K::Half) { strike(&mut g, h as u32, 1.0, 0, pen); } } } else { tap(&mut g, t, u, 18.0, 0, pen, &mut got); if got.iter().any(|i| *i as usize >= g.n.len()) { got.clear(); } }
                let mut d = vec![false; g.n.len()]; g.spread(&old, &mut d); b.set_geo(g, &d, Op::default());
            }
            let j = l.header().into_iter().chain(l.drain(0)).collect::<Vec<u8>>(); let (q, ok, _) = Lesson::parse(&j).unwrap(); assert!(!q.hurt && ok == j.len()); let f = l.full(); let q2 = Lesson::parse(&f).unwrap().0; assert!(!q2.hurt); assert_eq!(look(&q2)[0].1.len(), look(&l)[0].1.len()); assert!(q.pages[0].1.strokes.iter().filter(|s| s.alive).all(|s| s.bbox.x0.is_finite() && s.bbox.y1.is_finite())); let _ = V::default();
        }
    }
    #[test] fn a_broken_number_does_not_break_the_file() {
        let mut l = Lesson::default(); let b = &mut l.pages[0].1; let s = |x: f32| Seg { a: [x, 1.0], b: [9.0, 9.0], r: [2.0; 2], d: [1.0; 2] }; b.put(0, 0, &[s(f32::NAN)], None); b.put(1, 0, &[s(5.0)], None); let q = Lesson::parse(&l.full()).unwrap().0; assert!(!q.hurt); assert_eq!(q.pages[0].1.alive, 2);
    }
    #[test] fn saver_appends_after_a_torn_tail() {
        let p = std::env::temp_dir().join(format!("bp-{}.bang", std::process::id())); let mut l = Lesson::default(); let j = scene(&mut l); write_all(&p, &j[..j.len() - 5]).unwrap();
        let (mut a, ok, _) = Lesson::open(&p).unwrap(); let mut s = Saver::new(p.clone(), ok as u64).unwrap(); a.pages[1].1.add(0, 0, &[Seg { a: [9.0, 9.0], b: [9.0, 9.0], r: [1.0; 2], d: [1.0; 2] }]); s.write(a.drain(1)); assert!(s.finish());
        let (b, _, _) = Lesson::open(&p).unwrap(); assert_eq!(look(&a), look(&b)); std::fs::remove_file(&p).unwrap();
    }
}
