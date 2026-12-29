//! Dựng thử PDF ra ảnh PPM và đo thời gian: thu_pdf file.pdf thu-muc-ra [rộng]
fn main() {
    let a: Vec<String> = std::env::args().collect(); let w = a.get(3).and_then(|w| w.parse().ok()).unwrap_or(2400); let t = std::time::Instant::now();
    let d = match bangphan::mopdf::Doc::open(std::sync::Arc::new(std::fs::read(&a[1]).unwrap())) { Ok(d) => d, Err(e) => { println!("{}: {e}", a[1]); return; } }; println!("{}: {} trang, mở {:?}", a[1], d.sizes.len(), t.elapsed());
    for n in 0..d.sizes.len().min(3) { let t = std::time::Instant::now(); let Some((w, h, px)) = d.page(n, w, true) else { println!("  trang {n}: hỏng"); continue }; println!("  trang {}: {w}x{h} {:?}", n + 1, t.elapsed());
        let mut o = format!("P6\n{w} {h}\n255\n").into_bytes(); for q in px.chunks_exact(4) { let k = 1.0 - q[3] as f32 / 255.0; o.extend([(q[2] as f32 + 3.0 * k) as u8, (q[1] as f32 + 110.0 * k).min(255.0) as u8, (q[0] as f32 + 52.0 * k).min(255.0) as u8]); } let f = std::path::Path::new(&a[1]).file_stem().unwrap().to_string_lossy().into_owned(); std::fs::write(format!("{}/{f}-{n}.ppm", a[2]), o).unwrap(); }
}
