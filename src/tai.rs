//! Luồng tải ảnh và trang PDF: việc nặng làm ở đây để tay viết không bao giờ phải chờ.
use crate::gpu::{decode, wic, SMALL};
use bangphan::mopdf::{open_entry, read_entry, Doc};
use std::sync::{mpsc::{channel, Receiver}, Arc, Condvar, Mutex};
use windows::Win32::{Foundation::*, System::Com::*, UI::WindowsAndMessaging::PostMessageW};

/// Một việc: ảnh số `id` rộng chừng `w` điểm. `doc` là file PDF chứa trang đó.
#[derive(Clone)]
pub struct Job { pub id: u32, pub w: u32, pub data: Arc<Vec<u8>>, pub doc: Option<Arc<Vec<u8>>>, pub board: bool, pub lesson: u32 }
pub struct Done { pub id: u32, pub lesson: u32, pub board: bool, pub px: Option<(u32, u32, Vec<u8>)> }
pub struct Loader { q: Arc<(Mutex<Vec<Job>>, Condvar)>, pub rx: Receiver<Done> }
pub const MSG: u32 = 0x8000 + 7;

impl Loader {
    pub fn new(h: HWND) -> Loader {
        let q: Arc<(Mutex<Vec<Job>>, Condvar)> = Default::default(); let (tx, rx) = channel(); let (q2, h) = (q.clone(), h.0 as isize);
        // chỗ chứa ngăn xếp rộng rãi vì PDF có thể lồng nhau rất sâu
        let _ = std::thread::Builder::new().stack_size(16 << 20).spawn(move || unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED); let f = wic().ok(); let mut docs: Vec<(usize, Arc<Vec<u8>>, Option<Doc>)> = vec![];
            loop {
                let j = { let mut g = q2.0.lock().unwrap(); while g.is_empty() { g = q2.1.wait(g).unwrap(); } g.remove(0) };
                let px = match (&j.doc, read_entry(&j.data)) {
                    (Some(d), Some((_, n))) => {
                        let k = Arc::as_ptr(d) as usize; if !docs.iter().any(|x| x.0 == k) { if docs.len() > 2 { docs.remove(0); } docs.push((k, d.clone(), open_entry(d).ok())); }
                        docs.iter().find(|x| x.0 == k).and_then(|x| x.2.as_ref()).and_then(|x| x.page(n as usize, j.w, j.board))
                    }
                    _ => f.as_ref().and_then(|f| decode(f, &j.data, if j.id & SMALL != 0 { 400 } else { 4096 }).ok()),
                };
                if tx.send(Done { id: j.id, lesson: j.lesson, board: j.board, px }).is_err() { return; }
                let _ = PostMessageW(Some(HWND(h as _)), MSG, WPARAM(0), LPARAM(0));
            }
        });
        Loader { q, rx }
    }
    /// Thay toàn bộ hàng chờ: thứ đang cần nhìn đứng đầu, thứ đã cuộn qua thì khỏi làm.
    pub fn want(&self, v: Vec<Job>) { let mut g = self.q.0.lock().unwrap(); *g = v; if !g.is_empty() { self.q.1.notify_one(); } }
}
