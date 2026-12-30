// Extra shapes of the same loop, plus the raw coords_slice() loop as a lower bound.
use geo_traits::*;
use std::hint::black_box;
use std::time::Instant;
use wkb::Endianness;

const N: usize = 10_000;

fn line(le: bool, dims: usize) -> Vec<u8> {
    let u = |v: u32| if le { v.to_le_bytes() } else { v.to_be_bytes() };
    let f = |v: f64| if le { v.to_le_bytes() } else { v.to_be_bytes() };
    let mut b = vec![le as u8];
    b.extend(u(if dims == 3 { 1002 } else { 2 }));
    b.extend(u(N as u32));
    for i in 0..N * dims { b.extend(f((i as f64).sin() * 100.0)); }
    b
}
fn multipoint(le: bool) -> Vec<u8> {
    let u = |v: u32| if le { v.to_le_bytes() } else { v.to_be_bytes() };
    let f = |v: f64| if le { v.to_le_bytes() } else { v.to_be_bytes() };
    let mut b = vec![le as u8];
    b.extend(u(4)); b.extend(u(N as u32));
    for i in 0..N { b.push(le as u8); b.extend(u(1)); b.extend(f(i as f64)); b.extend(f(-(i as f64))); }
    b
}

#[inline(never)]
pub fn bounds_ref(g: &wkb::reader::Wkb) -> [f64; 4] {
    let GeometryType::LineString(l) = g.as_type() else { panic!() };
    let mut r = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for c in l.coords() { r[0] = r[0].min(c.x()); r[1] = r[1].min(c.y()); r[2] = r[2].max(c.x()); r[3] = r[3].max(c.y()); }
    r
}
#[inline(never)]
pub fn bounds_branch(g: &wkb::reader::Wkb) -> [f64; 4] {
    let GeometryType::LineString(l) = g.as_type() else { panic!() };
    let mut r = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for c in l.coords() {
        let (x, y) = (c.x(), c.y());
        if x < r[0] { r[0] = x } if y < r[1] { r[1] = y } if x > r[2] { r[2] = x } if y > r[3] { r[3] = y }
    }
    r
}
#[inline(never)]
pub fn sum_xy(g: &wkb::reader::Wkb) -> f64 {
    let GeometryType::LineString(l) = g.as_type() else { panic!() };
    let mut s = 0.0;
    for c in l.coords() { s += c.x() + c.y(); }
    s
}
#[inline(never)]
pub fn sum_nth(g: &wkb::reader::Wkb) -> f64 {
    let GeometryType::LineString(l) = g.as_type() else { panic!() };
    let mut s = 0.0;
    for c in l.coords() { for i in 0..c.dim().size() { s += c.nth_or_panic(i); } }
    s
}
#[inline(never)]
pub fn collect(g: &wkb::reader::Wkb, out: &mut Vec<(f64, f64)>) {
    let GeometryType::LineString(l) = g.as_type() else { panic!() };
    out.clear();
    out.extend(l.coords().map(|c| (c.x(), c.y())));
}
#[inline(never)]
pub fn multipoint_bounds(g: &wkb::reader::Wkb) -> [f64; 4] {
    let GeometryType::MultiPoint(l) = g.as_type() else { panic!() };
    let mut r = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for p in l.points() { if let Some(c) = p.coord() { r[0] = r[0].min(c.x()); r[1] = r[1].min(c.y()); r[2] = r[2].max(c.x()); r[3] = r[3].max(c.y()); } }
    r
}
#[inline(never)]
pub fn raw_bounds(g: &wkb::reader::Wkb) -> [f64; 4] {
    let GeometryType::LineString(l) = g.as_type() else { panic!() };
    let mut r = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    let stride = l.dimension_size() * 8;
    let le = matches!(l.byte_order(), Endianness::LittleEndian);
    let rd = |b: &[u8]| -> [u8; 8] { b.try_into().unwrap() };
    if le { for c in l.coords_slice().chunks_exact(stride) { let (x, y) = (f64::from_le_bytes(rd(&c[..8])), f64::from_le_bytes(rd(&c[8..16])));
        r[0] = r[0].min(x); r[1] = r[1].min(y); r[2] = r[2].max(x); r[3] = r[3].max(y); } }
    else { for c in l.coords_slice().chunks_exact(stride) { let (x, y) = (f64::from_be_bytes(rd(&c[..8])), f64::from_be_bytes(rd(&c[8..16])));
        r[0] = r[0].min(x); r[1] = r[1].min(y); r[2] = r[2].max(x); r[3] = r[3].max(y); } }
    r
}
macro_rules! raw_loop { ($g:expr, |$x:ident, $y:ident| $body:block) => {{
    let GeometryType::LineString(l) = $g.as_type() else { panic!() };
    let stride = l.dimension_size() * 8;
    let rd = |b: &[u8]| -> [u8; 8] { b.try_into().unwrap() };
    if matches!(l.byte_order(), Endianness::LittleEndian) { for c in l.coords_slice().chunks_exact(stride) { let ($x, $y) = (f64::from_le_bytes(rd(&c[..8])), f64::from_le_bytes(rd(&c[8..16]))); $body } }
    else { for c in l.coords_slice().chunks_exact(stride) { let ($x, $y) = (f64::from_be_bytes(rd(&c[..8])), f64::from_be_bytes(rd(&c[8..16]))); $body } }
}}}
#[inline(never)]
pub fn raw_branch(g: &wkb::reader::Wkb) -> [f64; 4] {
    let mut r = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    raw_loop!(g, |x, y| { if x < r[0] { r[0] = x } if y < r[1] { r[1] = y } if x > r[2] { r[2] = x } if y > r[3] { r[3] = y } });
    r
}
#[inline(never)]
pub fn raw_sum_xy(g: &wkb::reader::Wkb) -> f64 { let mut s = 0.0; raw_loop!(g, |x, y| { s += x + y; }); s }
#[inline(never)]
pub fn raw_collect(g: &wkb::reader::Wkb, out: &mut Vec<(f64, f64)>) { out.clear(); raw_loop!(g, |x, y| { out.push((x, y)); }); }
trait D { fn dimension_size(&self) -> usize; }
impl D for wkb::reader::LineString<'_> { fn dimension_size(&self) -> usize { self.dim().size() } }

fn time<R>(name: &str, mut f: impl FnMut() -> R) {
    let mut best: Vec<f64> = (0..60).map(|_| {
        let t = Instant::now();
        for _ in 0..50 { black_box(f()); }
        t.elapsed().as_nanos() as f64 / (50 * N) as f64
    }).collect();
    best.sort_by(f64::total_cmp);
    println!("{name}\t{:.3}", best[best.len() / 2]);
}

fn main() {
    let mut out = Vec::with_capacity(N);
    for (o, le) in [("le", true), ("be", false)] {
        for dims in [2, 3] {
            let b = line(le, dims);
            let g = wkb::reader::read_wkb(&b).unwrap();
            let t = format!("{dims}d {o}");
            assert_eq!(bounds_ref(&g), raw_bounds(&g));
            assert_eq!(bounds_branch(&g), raw_bounds(&g));
            time(&format!("raw_bounds {t}"), || raw_bounds(black_box(&g)));
            time(&format!("bounds_min_max {t}"), || bounds_ref(black_box(&g)));
            time(&format!("raw_branch {t}"), || raw_branch(black_box(&g)));
            time(&format!("bounds_branch {t}"), || bounds_branch(black_box(&g)));
            time(&format!("raw_sum_xy {t}"), || raw_sum_xy(black_box(&g)));
            time(&format!("sum_xy {t}"), || sum_xy(black_box(&g)));
            time(&format!("sum_nth {t}"), || sum_nth(black_box(&g)));
            time(&format!("raw_collect {t}"), || raw_collect(black_box(&g), &mut out));
            time(&format!("collect {t}"), || collect(black_box(&g), &mut out));
        }
        let b = multipoint(le);
        let g = wkb::reader::read_wkb(&b).unwrap();
        time(&format!("multipoint_bounds 2d {o}"), || multipoint_bounds(black_box(&g)));
    }
}
