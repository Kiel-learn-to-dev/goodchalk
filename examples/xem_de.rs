//! Xem trước một đề .tex dưới dạng SVG: cargo run --release --example xem_de -- de.tex ra.svg [cỡ chữ] [số dòng trống] [chỉ trang này]
use bangphan::*;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let src = std::fs::read_to_string(&a[1]).unwrap(); let d = tex::parse(&src);
    let f = |i: usize, d: f32| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(d); let st = de::Style::of((WHITE, 2.2, Feel { contrast: 0.6, direction: false, kind: 0 }), f(3, 54.0), f(4, 4.0) as u32);
    let mut r = de::write(&d, &st, &mut |_| None); if let Some(k) = a.get(5).and_then(|v| v.parse::<usize>().ok()) { r.pages = vec![r.pages.remove(k)]; } println!("{} trang, {} câu, lệnh lạ {:?}, thiếu chữ {}, tikz {}, giấu {} lời giải", r.pages.len(), r.questions, d.unknown, r.lost, d.tikz, d.solutions);
    let mut o = String::new(); let h: f32 = r.pages.iter().map(|b| page_height(b.bottom) + GAP).sum(); let n: usize = r.pages.iter().map(|b| b.segs.len()).sum(); println!("{n} đoạn");
    o += &format!("<svg xmlns='http://www.w3.org/2000/svg' width='1250' height='{}' viewBox='0 0 2500 {h}'><rect width='2500' height='{h}' fill='#036e34'/><g stroke='#26734d' stroke-width='2'>", h / 2.0); let mut y0 = 0.0;
    for b in &r.pages { let ph = page_height(b.bottom); let mut y = 0.0; while y < ph { o += &format!("<path d='M0 {0}H2500'/>", y0 + y); y += 55.0; } let mut x = 0.0; while x < 2500.0 { o += &format!("<path d='M{x} {y0}V{}'/>", y0 + ph); x += 55.0; } y0 += ph + GAP; }
    o += "</g><g fill='none' stroke-linecap='round'>"; y0 = 0.0;
    for b in &r.pages { for (i, s) in b.strokes.iter().enumerate() { if de::is_mark(b, i as u32) { continue; } let c = if s.color == YELLOW { "#ffe600" } else { "#f5f7f0" }; let v = &b.segs[s.first as usize..(s.first + s.count) as usize]; let mut p = String::new(); let mut last = [f32::NAN; 2]; for g in v { if g.a != last { p += &format!("M{:.1} {:.1}", g.a[0], g.a[1] + y0); } p += &format!("L{:.1} {:.1}", g.b[0], g.b[1] + y0); last = g.b; } let w = v.iter().map(|g| g.r[0]).sum::<f32>() / v.len().max(1) as f32 * 2.0; o += &format!("<path d='{p}' stroke='{c}' stroke-width='{w:.1}'/>"); }
        for p in de::parts(b) { o += &format!("<path d='M20 {0}V{1}' stroke='#f80' stroke-width='6'/>", p.y0 + y0 + 6.0, p.y1 + y0 - 6.0); } y0 += page_height(b.bottom) + GAP; }
    std::fs::write(&a[2], o + "</g></svg>").unwrap(); let mut col = [[0.96, 0.97, 0.94, 1.0]; 30]; col[YELLOW as usize] = [1.0, 0.9, 0.0, 1.0]; let v: Vec<&Board> = r.pages.iter().collect(); for (p, n) in [(pdf::Paper::Board, "bang.pdf"), (pdf::Paper::White, "in.pdf")] { std::fs::write(a[2].replace("svg", n), pdf::export(&v, p, &col, |_| None)).unwrap(); }
}
