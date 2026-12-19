//! Draws the five computers in art/*.svg. Run `npm run art` after changing a shape; the files are committed.
//! They are image files, not markup, so every browser draws the same soft shadows, both themes share one set,
//! and no page carries drawing code. The shapes are generic on purpose, not portraits of a product.
//!
//! Numbers are written as the first version of this drawing code (JavaScript) wrote them, so the files stay
//! byte for byte the same: one decimal place, rounding halves away from zero, and no "-0".
use crate::Result;
use std::{f64::consts::FRAC_1_SQRT_2, f64::consts::PI, fs};

const W: f64 = 480.0;
const H: f64 = 368.0;
const FLOOR: f64 = 322.0;
/// The raised view the logo and the memory stack share.
const C: f64 = 1.74;
const S: f64 = 0.88;
/// Handle length of a 45° arc.
const K: f64 = 0.2652;

/// One drawing, from its own document.
type Drawing = fn(&mut Doc) -> String;
type P2 = [f64; 2];
type P3 = [f64; 3];
/// A flat plane: two numbers to a place on the stage.
type Plane<'a> = &'a dyn Fn(f64, f64) -> P3;

pub fn run() -> Result {
    let folder = crate::root().join("art");
    fs::create_dir_all(&folder)?;
    let drawings: [(&str, Drawing); 5] = [
        ("laptop", laptop),
        ("mini", mini),
        ("desktop", desktop),
        ("tower", tower),
        ("card", card),
    ];
    for (name, draw) in drawings {
        let mut doc = Doc::default();
        let body = draw(&mut doc);
        let svg = [
            &format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{W}\" height=\"{H}\" viewBox=\"0 0 {W} {H}\" "),
            "fill=\"none\" ",
            "stroke-linecap=\"round\" stroke-linejoin=\"round\"><defs><filter id=\"far\" x=\"-30%\" y=\"-40%\" ",
            "width=\"160%\" height=\"190%\"><feGaussianBlur stdDeviation=\"15\"/></filter><filter id=\"near\" ",
            "x=\"-20%\" y=\"-30%\" width=\"140%\" height=\"170%\"><feGaussianBlur stdDeviation=\"4\"/></filter>",
            &doc.defs.concat(),
            "</defs>",
            // Shadows are drawn in black.
            &body.replace("\" filter=\"url(", "\" fill=\"#000\" filter=\"url("),
            "</svg>",
        ]
        .concat();
        fs::write(folder.join(format!("{name}.svg")), &svg)?;
        println!("art: {name}.svg {:.1} KB", svg.len() as f64 / 1024.0);
    }
    Ok(())
}

// ---------- Numbers, as JavaScript writes them ----------

/// A number as JavaScript prints it: the shortest form that reads back the same, and 0 for -0.
fn js(v: f64) -> String {
    if v == 0.0 { "0".into() } else { v.to_string() }
}

/// JavaScript's `+v.toFixed(1)`. Rust rounds an exact half to even, JavaScript away from zero; an exact half at
/// the second decimal only happens for quarters (x.25 and x.75), so those are rounded here by hand.
fn fixed1(v: f64) -> f64 {
    let quarters = v * 4.0;
    if quarters.fract() == 0.0 && quarters.abs() % 2.0 == 1.0 {
        return v.signum() * ((v.abs() * 10.0).floor() + 1.0) / 10.0;
    }
    format!("{v:.1}").parse().unwrap_or(v)
}

/// One coordinate, to a tenth.
fn n(v: f64) -> String {
    js(fixed1(v))
}

// ---------- The document: gradients and clips, numbered in the order they're made ----------

#[derive(Default)]
struct Doc {
    ids: u32,
    defs: Vec<String>,
}

/// (offset, colour, opacity)
type Stop = (f64, &'static str, Option<f64>);

fn stops(list: &[Stop]) -> String {
    list.iter()
        .map(|(o, c, a)| {
            let opacity = a.map_or_else(String::new, |a| format!(" stop-opacity=\"{}\"", js(a)));
            format!("<stop offset=\"{}\" stop-color=\"{c}\"{opacity}/>", js(*o))
        })
        .collect()
}

impl Doc {
    fn id(&mut self, kind: char) -> String {
        let id = format!("{kind}{}", self.ids);
        self.ids += 1;
        id
    }

    /// A gradient between two places on the stage.
    fn grad(&mut self, [x1, y1]: P2, [x2, y2]: P2, list: &[Stop]) -> String {
        let id = self.id('g');
        self.defs.push(format!(
            "<linearGradient id=\"{id}\" gradientUnits=\"userSpaceOnUse\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\">{}\
             </linearGradient>",
            n(x1),
            n(y1),
            n(x2),
            n(y2),
            stops(list)
        ));
        format!("url(#{id})")
    }

    fn glow(&mut self, [x, y]: P2, r: f64, list: &[Stop]) -> String {
        let id = self.id('g');
        self.defs.push(format!(
            "<radialGradient id=\"{id}\" gradientUnits=\"userSpaceOnUse\" cx=\"{}\" cy=\"{}\" r=\"{}\">{}\
             </radialGradient>",
            n(x),
            n(y),
            js(r),
            stops(list)
        ));
        format!("url(#{id})")
    }

    fn clip(&mut self, d: &str) -> String {
        let id = self.id('c');
        self.defs
            .push(format!("<clipPath id=\"{id}\"><path d=\"{d}\"/></clipPath>"));
        format!("url(#{id})")
    }

    /// A solid with rounded corners: walls that turn the corner, a lit top and a fine bright edge.
    fn solid(&mut self, st: &Stage, [u0, v0, u1, v1]: [f64; 4], z: f64, h: f64, r: f64) -> String {
        let ([l, _], [f, _], [rr, _]) = (st.at([u0, v1, 0.0]), st.at([u1, v1, 0.0]), st.at([u1, v0, 0.0]));
        let top = st.round(&flat(z + h), u0, v0, u1, v1, [r; 4]);
        let walls = fill(
            &st.walls([u0, v0, u1, v1], z, h, r),
            &self.grad([l + r * 0.5, 0.0], [rr - r * 0.5, 0.0], &metal_wall((f - l) / (rr - l))),
        );
        walls
            + &fill(
                &top,
                &self.grad(st.at([u0, v0, z + h]), st.at([u1, v1, z + h]), &METAL_TOP),
            )
            + &draw(&top, "#ffffff", 1.0, " opacity=\".75\"")
    }
}

const METAL_TOP: [Stop; 5] = [
    (0.0, "#ffffff", None),
    (0.3, "#e9e6df", None),
    (0.46, "#f7f5f0", None),
    (0.72, "#dcd9d0", None),
    (1.0, "#c9c5ba", None),
];

/// Brushed metal round a corner: bright where the wall turns (`turn`, 0 to 1 across the drawing).
fn metal_wall(turn: f64) -> [Stop; 7] {
    [
        (0.0, "#a8a499", None),
        (0.04, "#d6d2c8", None),
        (turn - 0.1, "#c4c0b5", None),
        (turn - 0.035, "#f4f2ec", None),
        (turn + 0.03, "#a39f94", None),
        (0.95, "#807c72", None),
        (1.0, "#6a665d", None),
    ]
}

fn fill(d: &str, f: &str) -> String {
    fill_with(d, f, "")
}
fn fill_with(d: &str, f: &str, rest: &str) -> String {
    format!("<path d=\"{d}\" fill=\"{f}\"{rest}/>")
}
fn draw(d: &str, c: &str, w: f64, rest: &str) -> String {
    format!("<path d=\"{d}\" stroke=\"{c}\" stroke-width=\"{}\"{rest}/>", js(w))
}

/// Contact shadow, tight and dark, over a wide soft one.
fn shadow(d: &str) -> String {
    let (dx, dy) = (-5.0_f64, 9.0_f64);
    format!(
        "<path d=\"{d}\" filter=\"url(#far)\" opacity=\".34\" transform=\"translate({} {})\"/><path d=\"{d}\" \
         filter=\"url(#near)\" opacity=\".4\" transform=\"translate({} {})\"/>",
        js(dx * 1.6),
        js(dy * 1.7),
        js(dx * 0.5),
        js(dy * 0.5)
    )
}

fn flat(z: f64) -> impl Fn(f64, f64) -> P3 {
    move |x, y| [x, y, z]
}

// ---------- The stage: a drawing centred by its footprint ----------

/// u runs right and towards you, v runs left and towards you, z runs up.
struct Stage {
    ox: f64,
    oy: f64,
    zoom: f64,
}

/// Two 45° curves round a corner.
struct Corner {
    start: P2,
    mid: P2,
    end: P2,
    first: [P2; 3],
    second: [P2; 3],
}

impl Stage {
    fn new(w: f64, d: f64, shift_y: f64, zoom: f64) -> Self {
        Self {
            ox: W / 2.0 - ((w - d) / 2.0) * C * zoom,
            oy: FLOOR + shift_y - (w + d) * S * zoom,
            zoom,
        }
    }

    fn at(&self, [u, v, z]: P3) -> P2 {
        [
            self.ox + (u - v) * C * self.zoom,
            self.oy + (u + v) * S * self.zoom - z * 2.0 * self.zoom,
        ]
    }

    fn p(&self, q: P3) -> String {
        let [x, y] = self.at(q);
        format!("{} {}", n(x), n(y))
    }

    fn poly(&self, qs: &[P3]) -> String {
        ["M", &qs.iter().map(|q| self.p(*q)).collect::<Vec<_>>().join("L"), "Z"].concat()
    }

    fn line(&self, qs: &[P3]) -> String {
        ["M", &qs.iter().map(|q| self.p(*q)).collect::<Vec<_>>().join("L")].concat()
    }

    /// Round a corner from direction `a` to direction `b`, on any flat plane.
    fn corner(centre: P2, a: P2, b: P2, r: f64) -> Corner {
        let add = |parts: &[(P2, f64)]| -> P2 {
            [0, 1].map(|i| centre[i] + parts.iter().fold(0.0, |t, (vec, k)| t + vec[i] * k * r))
        };
        let m = FRAC_1_SQRT_2;
        let mid = add(&[(a, m), (b, m)]);
        Corner {
            start: add(&[(a, 1.0)]),
            mid,
            end: add(&[(b, 1.0)]),
            first: [add(&[(a, 1.0), (b, K)]), add(&[(a, m + K * m), (b, m - K * m)]), mid],
            second: [
                add(&[(a, m - K * m), (b, m + K * m)]),
                add(&[(a, K), (b, 1.0)]),
                add(&[(b, 1.0)]),
            ],
        }
    }

    /// A rounded rectangle on the plane `on`. Corners: top right, bottom right, bottom left, top left.
    fn round(&self, on: Plane, x0: f64, y0: f64, x1: f64, y1: f64, r: [f64; 4]) -> String {
        let corners = [
            Self::corner([x1 - r[0], y0 + r[0]], [0.0, -1.0], [1.0, 0.0], r[0]),
            Self::corner([x1 - r[1], y1 - r[1]], [1.0, 0.0], [0.0, 1.0], r[1]),
            Self::corner([x0 + r[2], y1 - r[2]], [0.0, 1.0], [-1.0, 0.0], r[2]),
            Self::corner([x0 + r[3], y0 + r[3]], [-1.0, 0.0], [0.0, -1.0], r[3]),
        ];
        let q = |xy: P2| self.p(on(xy[0], xy[1]));
        let mut out = String::new();
        for (i, c) in corners.iter().enumerate() {
            let curve: Vec<String> = c.first.iter().chain(&c.second).map(|xy| q(*xy)).collect();
            out += &[if i == 0 { "M" } else { "L" }, &q(c.start), "C", &curve.join(" ")].concat();
        }
        out + "Z"
    }

    /// The two walls you can see of a rounded box, as one shape that turns the corner.
    fn walls(&self, [u0, v0, u1, v1]: [f64; 4], z: f64, h: f64, r: f64) -> String {
        let at = |zz: f64| move |xy: &P2| self.p([xy[0], xy[1], zz]);
        let (lo, hi) = (at(z), at(z + h));
        let left = Self::corner([u0 + r, v1 - r], [-1.0, 0.0], [0.0, 1.0], r);
        let front = Self::corner([u1 - r, v1 - r], [0.0, 1.0], [1.0, 0.0], r);
        let right = Self::corner([u1 - r, v0 + r], [1.0, 0.0], [0.0, -1.0], r);
        let join = |pts: &[P2], f: &dyn Fn(&P2) -> String| pts.iter().map(f).collect::<Vec<_>>().join(" ");
        let back = |list: &[P2; 3], from: P2| [list[1], list[0], from];
        let front_lo: Vec<P2> = front.first.iter().chain(&front.second).copied().collect();
        [
            "M",
            &lo(&left.mid),
            "C",
            &join(&left.second, &lo),
            "L",
            &lo(&front.start),
            "C",
            &join(&front_lo, &lo),
            "L",
            &lo(&right.start),
            "C",
            &join(&right.first, &lo),
            "L",
            &hi(&right.mid),
            "C",
            &join(&back(&right.first, right.start), &hi),
            "L",
            &hi(&front.end),
            "C",
            &join(&back(&front.second, front.mid), &hi),
            " ",
            &join(&back(&front.first, front.start), &hi),
            "L",
            &hi(&left.end),
            "C",
            &join(&back(&left.second, left.mid), &hi),
            "Z",
        ]
        .concat()
    }
}

/// The toolbelt logo, pressed into a lid.
fn mark(st: &Stage, on: Plane, u: f64, v: f64, s: f64) -> String {
    let k = s / 24.0;
    let bar = |x0: f64, y0: f64, x1: f64, y1: f64, r: f64| {
        let scale = |a: f64| (a - 12.0) * k * 1.5;
        st.round(
            on,
            u + scale(x0),
            v + scale(y0),
            u + scale(x1),
            v + scale(y1),
            [r * k * 1.5; 4],
        )
    };
    let keys: String = [5.2, 10.4, 15.6]
        .iter()
        .map(|x| bar(*x, 8.3, x + 3.2, 12.7, 0.9))
        .collect();
    let d = [bar(2.5, 6.0, 21.5, 15.0, 2.2), keys, bar(5.0, 17.0, 19.0, 19.0, 1.0)].concat();
    fill_with(&d, "#1c1d1b", " fill-rule=\"evenodd\" opacity=\".82\"")
}

/// A port in the right-hand wall of a box `a` across.
fn port(st: &Stage, a: f64, x: f64, z: f64, w: f64) -> String {
    let wall = |q: f64, y: f64| [a, a - q, y];
    fill(
        &st.round(&wall, a - x - w, z - 1.7, a - x + 2.0, z + 1.7, [1.6; 4]),
        "#25262a",
    )
}

/// Curved fan blades on any plane.
fn blades(st: &Stage, on: Plane, x: f64, y: f64, r0: f64, r1: f64, count: u32) -> String {
    let q = |r: f64, t: f64| st.p(on(x + t.cos() * r, y + t.sin() * r));
    let c = f64::from(count);
    (0..count)
        .map(|i| {
            let t = (f64::from(i) / c) * PI * 2.0;
            let half = f64::midpoint(r0, r1);
            [
                "M",
                &q(r0, t),
                "Q",
                &q(half, t + 0.1),
                " ",
                &q(r1, t + 0.55),
                "L",
                &q(r1, t + 0.55 + 4.0 / c),
                "Q",
                &q(half, t + 0.1 + 2.6 / c),
                " ",
                &q(r0, t + 2.0 / c),
                "Z",
            ]
            .concat()
        })
        .collect()
}

// ---------- The drawings ----------

fn laptop(doc: &mut Doc) -> String {
    let (w, d, b) = (124.0, 84.0, 4.5);
    let st = Stage::new(w, d, 4.0, 0.87);
    // The screen, leaning back from the hinge. x runs 0 to w and y 0 to 80 across it.
    let lid = |x: f64, y: f64| {
        let (x, y) = (x / w, y / 80.0);
        [x * w, -19.0 * y, b + 77.0 * y]
    };
    let behind = |x: f64, y: f64| {
        let q = lid(x, y);
        [q[0], q[1] - 3.0, q[2] - 0.4]
    };
    let face = st.round(&lid, 0.0, 0.0, w, 80.0, [1.5, 6.0, 6.0, 1.5]);
    let glass = st.round(&lid, 1.1, 1.4, w - 1.1, 78.9, [1.0, 5.0, 5.0, 1.0]);
    let screen = st.round(&lid, 4.4, 5.0, w - 4.4, 75.6, [1.4, 2.4, 2.4, 1.4]);
    let inside = doc.clip(&screen);
    let row = |y: f64, x0: f64, x1: f64| st.line(&[lid(x0, y), lid(x1, y)]);
    let deck = flat(b);
    // Keys: five rows of square caps and a space bar, each with a lit upper edge. A round-jointed outline in
    // the same colour softens each cap's corners.
    let (mut caps, mut tips) = (String::new(), String::new());
    let mut key = |u: f64, v: f64, kw: f64, kh: f64| {
        caps += &st.poly(&[
            [u + 0.7, v + 0.7, b],
            [u + kw - 0.7, v + 0.7, b],
            [u + kw - 0.7, v + kh - 0.7, b],
            [u + 0.7, v + kh - 0.7, b],
        ]);
        tips += &st.line(&[[u + 0.8, v + 0.2, b], [u + kw - 0.8, v + 0.2, b]]);
    };
    let (left, unit) = (11.4, 7.28);
    for r in 0..4 {
        for k in 0..14 {
            key(left + f64::from(k) * unit, 10.2 + f64::from(r) * 7.2, 6.1, 6.1);
        }
    }
    for (u, kw) in [
        (0.0, 6.1),
        (7.28, 6.1),
        (14.56, 8.2),
        (23.9, 43.4),
        (68.4, 8.2),
        (77.7, 6.1),
        (85.0, 6.1),
        (92.3, 6.1),
    ] {
        key(left + u, 39.0, kw, 6.1);
    }
    let pad = st.round(&deck, 40.0, 51.5, 84.0, 78.5, [2.6; 4]);
    let shell = [(0.0, "#f4f2ec", None), (0.6, "#b9b5aa", None), (1.0, "#77736a", None)];
    let keys = [(0.0, "#4a4d4a", None), (0.5, "#2d2f2d", None), (1.0, "#1b1c1b", None)];
    let mut out = shadow(&st.round(&flat(0.0), 0.0, 0.0, w, d, [8.0; 4]));
    out += &fill(
        &st.round(&behind, 0.0, 0.0, w, 80.0, [1.5, 6.0, 6.0, 1.5]),
        &doc.grad(st.at(behind(0.0, 80.0)), st.at(behind(w, 0.0)), &shell),
    );
    out += &doc.solid(&st, [0.0, 0.0, w, d], 0.0, b, 7.0);
    out += &fill(&st.round(&deck, 9.4, 8.2, 114.6, 47.2, [2.4; 4]), "#b7b3a8");
    out += &fill(&st.round(&deck, 9.9, 8.8, 114.1, 46.8, [2.2; 4]), "#0e0f0e");
    let g = doc.grad(st.at([10.0, 10.0, b]), st.at([114.0, 46.0, b]), &keys);
    out += &fill_with(&caps, &g, &format!(" stroke=\"{g}\" stroke-width=\"2.4\""));
    out += &draw(&tips, "#fff", 0.8, " opacity=\".26\"");
    let pad_grad = doc.grad(
        st.at([40.0, 51.0, b]),
        st.at([84.0, 78.0, b]),
        &[(0.0, "#f6f4ee", None), (1.0, "#d3cfc5", None)],
    );
    out += &fill(&pad, &pad_grad);
    out += &draw(&pad, "#8f8b80", 0.9, " opacity=\".55\"");
    out += &draw(
        &st.line(&[[50.0, d - 0.1, b - 0.2], [74.0, d - 0.1, b - 0.2]]),
        "#6f6b62",
        2.4,
        " opacity=\".75\"",
    );
    out += &draw(
        &st.line(&[[6.0, 1.4, b], [w - 6.0, 1.4, b]]),
        "#3a3b39",
        5.0,
        " opacity=\".85\"",
    );
    let warm = doc.glow(
        st.at([72.0, 2.0, b]),
        120.0,
        &[(0.0, "#34d399", Some(0.3)), (1.0, "#34d399", Some(0.0))],
    );
    out += &fill(&st.round(&deck, 0.0, 0.0, w, d, [7.0; 4]), &warm);
    out += &fill(&face, "#8f8c82");
    out += &fill(&glass, "#0b0c0b");
    let night = [(0.0, "#1c3b30", None), (0.45, "#10201a", None), (1.0, "#0a100d", None)];
    out += &fill(
        &screen,
        &doc.grad(st.at(lid(8.0, 78.0)), st.at(lid(118.0, 4.0)), &night),
    );
    out += &format!("<g clip-path=\"{inside}\">");
    let lit = doc.glow(
        st.at(lid(98.0, 12.0)),
        190.0,
        &[(0.0, "#1fae7e", Some(0.5)), (1.0, "#1fae7e", Some(0.0))],
    );
    out += &fill(&screen, &lit);
    let dots = [row(68.0, 12.0, 12.01), row(68.0, 17.5, 17.51), row(68.0, 23.0, 23.01)].concat();
    out += &draw(&dots, "#ffffff", 4.6, " opacity=\".3\"");
    out += &fill(&st.round(&lid, 52.0, 49.0, 112.0, 62.0, [4.0; 4]), "#34d399");
    out += &draw(&row(55.5, 59.0, 103.0), "#06291c", 4.0, " opacity=\".78\"");
    out += &draw(
        &[row(39.0, 13.0, 92.0), row(30.0, 13.0, 78.0), row(21.0, 13.0, 60.0)].concat(),
        "#f3f1ea",
        4.2,
        "",
    );
    out += &draw(&row(12.0, 13.0, 17.5), "#34d399", 4.6, "");
    out += &fill_with(
        &st.poly(&[lid(-4.0, 84.0), lid(44.0, 84.0), lid(8.0, 0.0), lid(-4.0, 0.0)]),
        "#fff",
        " opacity=\".06\"",
    );
    out += "</g>";
    out += &draw(
        &st.line(&[lid(6.0, 79.9), lid(w - 6.0, 79.9)]),
        "#fff",
        1.1,
        " opacity=\".9\"",
    );
    out + &fill(&st.round(&lid, 60.6, 76.5, 63.4, 78.0, [0.7; 4]), "#2d3b36")
}

/// The right-hand wall of a box `a` across, as a plane.
fn right_wall(a: f64) -> impl Fn(f64, f64) -> P3 {
    move |x, y| [a, a - x, y]
}

fn mini(doc: &mut Doc) -> String {
    let (a, h, r) = (92.0, 24.0, 17.0);
    let st = Stage::new(a, a, -12.0, 1.0);
    let z = flat(h + 4.0);
    let wall = right_wall(a);
    let mut out = shadow(&st.round(&flat(0.0), 2.0, 2.0, a - 2.0, a - 2.0, [r; 4]));
    out += &fill(&st.walls([7.0, 7.0, a - 7.0, a - 7.0], 0.0, 4.0, 13.0), "#26272a");
    out += &doc.solid(&st, [0.0, 0.0, a, a], 4.0, h, r);
    out += &draw(
        &st.round(&z, 6.0, 6.0, a - 6.0, a - 6.0, [12.5; 4]),
        "#fff",
        1.4,
        " opacity=\".7\"",
    );
    out += &draw(
        &st.round(&z, 6.6, 6.6, a - 6.0, a - 6.0, [12.5; 4]),
        "#a9a599",
        1.0,
        " opacity=\".5\"",
    );
    out += &mark(&st, &z, a / 2.0, a / 2.0, 21.0);
    out += &[0.0, 1.0]
        .map(|i: f64| port(&st, a, 60.0 - i * 11.0, 15.0, 6.0))
        .concat();
    out += &fill(&st.round(&wall, 64.0, 13.6, 66.8, 16.4, [1.35; 4]), "#5af0b6");
    out + &fill_with(
        &st.round(&wall, 60.5, 10.1, 70.3, 19.9, [4.8; 4]),
        "#34d399",
        " opacity=\".22\"",
    )
}

fn desktop(doc: &mut Doc) -> String {
    let (a, h, r) = (84.0, 50.0, 14.0);
    let st = Stage::new(a, a, -8.0, 1.0);
    let z = flat(h + 3.0);
    let wall = right_wall(a);
    let mut holes = String::new();
    for row in 0..6 {
        for k in 0..13 {
            let u = 15.0 + f64::from(k) * 4.5 + f64::from(row % 2) * 2.25;
            if u < 71.0 {
                let height = 10.0 + f64::from(row) * 4.2;
                holes += &st.line(&[[u, a, height], [u + 0.01, a, height]]);
            }
        }
    }
    let mut out = shadow(&st.round(&flat(0.0), 1.0, 1.0, a - 1.0, a - 1.0, [r; 4]));
    out += &fill(&st.walls([5.0, 5.0, a - 5.0, a - 5.0], 0.0, 3.0, 11.0), "#26272a");
    out += &doc.solid(&st, [0.0, 0.0, a, a], 3.0, h, r);
    out += &draw(
        &st.round(&z, 5.5, 5.5, a - 5.5, a - 5.5, [10.5; 4]),
        "#fff",
        1.4,
        " opacity=\".7\"",
    );
    out += &mark(&st, &z, a / 2.0, a / 2.0, 19.0);
    out += &draw(&holes, "#4c4a43", 3.1, "");
    out += &[0.0, 1.0]
        .map(|i: f64| port(&st, a, 60.0 - i * 11.0, 15.0, 6.0))
        .concat();
    out += &fill(&st.round(&wall, 43.0, 13.2, 58.0, 15.6, [1.1; 4]), "#25262a");
    out += &fill(&st.round(&wall, 63.4, 13.0, 66.2, 15.8, [1.35; 4]), "#5af0b6");
    out + &fill_with(
        &st.round(&wall, 59.9, 9.5, 69.7, 19.3, [4.8; 4]),
        "#34d399",
        " opacity=\".22\"",
    )
}

fn tower(doc: &mut Doc) -> String {
    let (w, d, h) = (48.0, 92.0, 106.0);
    let st = Stage::new(w, d, -4.0, 0.9);
    let side = |x: f64, y: f64| [w, d - x, y];
    let front = |x: f64, y: f64| [x, d, y];
    let window = st.round(&side, 6.0, 10.0, 86.0, 98.0, [4.0; 4]);
    let inside = doc.clip(&window);
    let vents: String = (0..13)
        .map(|i| f64::from(i) * 6.0 + 15.0)
        .map(|y| st.line(&[front(9.0, y), front(w - 9.0, y)]))
        .collect();
    let ring = |x: f64, y: f64, r: f64| st.round(&side, x - r, y - r, x + r, y + r, [r; 4]);
    let fan = |x: f64, y: f64, r: f64| {
        [
            fill(&ring(x, y, r), "#0a0c0b"),
            draw(&ring(x, y, r - 1.0), "#34d399", 2.0, " opacity=\".9\""),
            fill(&blades(&st, &side, x, y, r * 0.26, r * 0.82, 7), "#3c413e"),
            fill(&ring(x, y, r * 0.27), "#58f0b4"),
        ]
        .concat()
    };
    let mut out = shadow(&st.round(&flat(0.0), 1.0, 1.0, w - 1.0, d - 1.0, [5.0; 4]));
    out += &doc.solid(&st, [0.0, 0.0, w, d], 0.0, h, 6.0);
    out += &draw(&vents, "#57544b", 3.4, " opacity=\".85\"");
    out += &draw(
        &st.line(&[front(w / 2.0 - 4.0, 98.0), front(w / 2.0 + 4.0, 98.0)]),
        "#3fe0a6",
        2.6,
        "",
    );
    let glass = [(0.0, "#232a27", None), (1.0, "#0b0e0d", None)];
    out += &fill(
        &window,
        &doc.grad(st.at(side(0.0, 98.0)), st.at(side(86.0, 10.0)), &glass),
    );
    out += &format!("<g clip-path=\"{inside}\">");
    let lit = doc.glow(
        st.at(side(40.0, 50.0)),
        130.0,
        &[(0.0, "#1fae7e", Some(0.55)), (1.0, "#1fae7e", Some(0.0))],
    );
    out += &fill(&window, &lit);
    out += &fan(27.0, 76.0, 15.0);
    for i in 0..3 {
        let x = f64::from(i) * 8.0;
        out += &fill(
            &st.round(&side, 54.0 + x, 62.0, 59.0 + x, 92.0, [1.0; 4]),
            if i > 0 { "#4d524f" } else { "#79807b" },
        );
    }
    let card = [(0.0, "#f1efe8", None), (1.0, "#98948a", None)];
    out += &fill(
        &st.round(&side, 8.0, 26.0, 80.0, 46.0, [3.0; 4]),
        &doc.grad(st.at(side(8.0, 46.0)), st.at(side(80.0, 26.0)), &card),
    );
    out += &fan(26.0, 36.0, 8.4);
    out += &fan(50.0, 36.0, 8.4);
    out += &draw(
        &st.line(&[side(62.0, 36.0), side(76.0, 36.0)]),
        "#1a1b1a",
        4.0,
        " opacity=\".7\"",
    );
    out += &fill_with(
        &st.poly(&[side(-2.0, 104.0), side(36.0, 104.0), side(8.0, 4.0), side(-2.0, 4.0)]),
        "#fff",
        " opacity=\".08\"",
    );
    out += "</g>";
    out + &draw(&window, "#fff", 1.0, " opacity=\".35\"")
}

fn card(doc: &mut Doc) -> String {
    let (w, d, h) = (146.0, 62.0, 17.0);
    let st = Stage::new(w, d, -30.0, 1.0);
    let top = flat(h);
    let well = |doc: &mut Doc, u: f64, r: f64| {
        let ring = |q: f64| st.round(&top, u - q, 31.0 - q, u + q, 31.0 + q, [q; 4]);
        let (near, far) = (st.at([u - r, 31.0 - r, h]), st.at([u + r, 31.0 + r, h]));
        let mut out = fill(&ring(r + 2.0), "#b4b0a5");
        out += &fill(
            &ring(r),
            &doc.grad(near, far, &[(0.0, "#050605", None), (1.0, "#2a2d2b", None)]),
        );
        let blade = doc.grad(near, far, &[(0.0, "#6d716d", None), (1.0, "#2f3230", None)]);
        out += &fill(&blades(&st, &top, u, 31.0, 6.0, r - 1.6, 9), &blade);
        out += &draw(&ring(r), "#fff", 1.0, " opacity=\".3\"");
        let hub = doc.grad(
            st.at([u - 7.0, 24.0, h]),
            st.at([u + 7.0, 38.0, h]),
            &[(0.0, "#6ff0bb", None), (1.0, "#067350", None)],
        );
        out += &fill(&ring(7.0), &hub);
        out + &draw(&ring(7.0), "#a7ffd9", 1.0, " opacity=\".6\"")
    };
    let fins: String = (0..26)
        .map(|i| 12.0 + f64::from(i) * 4.8)
        .map(|u| st.line(&[[u, d, 5.0], [u, d, 12.5]]))
        .collect();
    let bracket = |x: f64, y: f64| [-4.0, x, y];
    let mut out = shadow(&st.round(&flat(0.0), 0.0, 0.0, w, d, [5.0; 4]));
    let steel = [(0.0, "#d9d6cc", None), (1.0, "#a29e93", None)];
    out += &fill(
        &st.round(&bracket, -3.0, -3.0, d + 3.0, 25.0, [1.6; 4]),
        &doc.grad(st.at([-4.0, -3.0, 25.0]), st.at([-4.0, d, 0.0]), &steel),
    );
    out += &fill(
        &st.poly(&[
            [-4.0, d + 3.0, 24.0],
            [-1.6, d + 3.0, 24.0],
            [-1.6, d + 3.0, -3.0],
            [-4.0, d + 3.0, -3.0],
        ]),
        "#7d796f",
    );
    for k in 0..4 {
        let v = f64::from(k) * 14.0;
        out += &draw(
            &st.line(&[[-4.0, 8.0 + v, 20.6], [-4.0, 14.0 + v, 20.6]]),
            "#5c594f",
            3.4,
            "",
        );
    }
    out += &fill(
        &st.poly(&[[36.0, d, -6.0], [96.0, d, -6.0], [96.0, d, 2.0], [36.0, d, 2.0]]),
        "#b98c3e",
    );
    let pins: String = (0..15)
        .map(|i| 39.0 + f64::from(i) * 4.0)
        .map(|u| st.line(&[[u, d, -5.4], [u, d, 1.0]]))
        .collect();
    out += &draw(&pins, "#f0cf86", 3.4, "");
    out += &doc.solid(&st, [0.0, 0.0, w, d], 0.0, h, 6.0);
    out += &draw(&fins, "#2c2d2b", 3.2, " opacity=\".8\"");
    out += &draw(
        &st.line(&[[72.8, 8.0, h], [72.8, d - 8.0, h]]),
        "#9b978c",
        1.4,
        " opacity=\".7\"",
    );
    out += &well(doc, 37.0, 24.0);
    out += &well(doc, 108.6, 24.0);
    let edge = st.line(&[[w, d - 14.0, 8.6], [w, 14.0, 8.6]]);
    out += &draw(&edge, "#34d399", 3.4, "");
    out + &draw(&edge, "#34d399", 9.0, " opacity=\".25\"")
}

#[cfg(test)]
mod tests {
    use super::{fixed1, js};

    #[test]
    fn numbers_read_as_javascript_writes_them() {
        assert_eq!(js(fixed1(1.25)), "1.3");
        assert_eq!(js(fixed1(-1.25)), "-1.3");
        assert_eq!(js(fixed1(0.35)), "0.3");
        assert_eq!(js(fixed1(-0.04)), "0");
        assert_eq!(js(fixed1(12.0)), "12");
        assert_eq!(js(9.0 * 1.7), "15.299999999999999");
    }
}
