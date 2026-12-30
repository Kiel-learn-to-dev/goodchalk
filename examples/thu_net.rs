//! Đọc các đường tay từ stdin (mỗi dòng một nét: x,y x,y ...), in ra đường sau khi làm mịn. Chỉ dùng khi thử.
use bangphan::{tay::Tay, *};
fn main() { let px: f32 = std::env::args().nth(1).map_or(1.0, |v| v.parse().unwrap()); for l in std::io::stdin().lines() { let l = l.unwrap(); let v: Vec<Pt> = l.split(' ').filter_map(|q| { let (a, b) = q.split_once(',')?; Some(Pt { x: a.parse().ok()?, y: b.parse().ok()?, p: 0.5 }) }).collect(); if v.is_empty() { continue; }
    let mut t = Tay::new(3.0, Feel { contrast: 0.0, direction: false, kind: 0 }, 0, px, v[0]); let mut o = vec![]; for p in &v[1..] { t.push(*p, &mut o); } o.extend(t.end()); println!("{},{} {}", o[0].a[0], o[0].a[1], o.iter().map(|s| format!("{:.2},{:.2}", s.b[0], s.b[1])).collect::<Vec<_>>().join(" ")); } }
