//! In đồng phân của các công thức phân tử: cargo run --example xem_dong_phan -- C4H10O C5H10
fn main() { for s in std::env::args().skip(1) { match bangphan::dongphan::tim(&s) { Ok(v) => for l in v { for d in l.ds { println!("{s}\t{}\t{}\t{}", l.ten, d.ten, d.smiles); } }, Err(e) => println!("{s}\tLỖI\t{e}\t") } } }
