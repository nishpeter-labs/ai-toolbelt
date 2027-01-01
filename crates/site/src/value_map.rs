//! Intelligence Index against cost, with a line joining the best score at each price.
use facts::Model;
use maud::{Html, html};
use rules::{
    models::{active, eff_at, frontier, lab_color, price_days, sample_cost},
    say, today,
    words::{date, fixed, price},
};

const TICKS: [f64; 13] = [0.005, 0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0];
/// Labels are placed for the smallest wide and narrow chart we draw. Larger charts only add room.
const WIDE: (f64, f64) = (620.0, 430.0);
const NARROW: (f64, f64) = (262.0, 360.0);
/// Offsets to try for a label, nearest first: x, y, and how far it shifts left (0, half or all of its width).
const TRIES: [[f64; 3]; 18] = [
    [12., 0., 0.],
    [-12., 0., 1.],
    [12., 10., 0.],
    [-12., -10., 1.],
    [12., -10., 0.],
    [-12., 10., 1.],
    [-9., -14., 1.],
    [9., -14., 0.],
    [9., 14., 0.],
    [-9., 14., 1.],
    [0., -17., 0.5],
    [0., 18., 0.5],
    [13., -27., 0.],
    [-13., -27., 1.],
    [13., 27., 0.],
    [-13., 27., 1.],
    // Where dots crowd, a line further out: under the name of the dot just above it.
    [13., 36., 0.],
    [-13., 36., 1.],
];
/// Two models at one point: the second name goes straight under the first.
const UNDER: [f64; 3] = [12., 17., 0.];

#[derive(Clone, Copy)]
struct Dot {
    m: &'static Model,
    c: f64,
    s: f64,
}
struct Spot {
    x: f64,
    y: f64,
    shift: f64,
}
struct Box4 {
    l: f64,
    r: f64,
    t: f64,
    b: f64,
}

/// What to draw.
#[derive(Default)]
pub struct Map<'a> {
    /// Only these labs, when given.
    pub labs: Option<&'a [&'a str]>,
    /// The day prices are worked out for. Today when empty.
    pub day: &'a str,
    pub effort: &'a str,
    /// Cost per benchmark task instead of the sample request.
    pub per_task: bool,
    pub zoom: bool,
    pub selected: Option<&'a str>,
    /// A shortlist to number and bring forward, in order.
    pub focus: &'a [&'a str],
    /// Dots are buttons that pick a model.
    pub picks: bool,
}

fn short(m: &Model) -> &str {
    m.name
        .0
        .strip_prefix("Claude ")
        .or_else(|| m.name.0.strip_prefix("Gemini 4 "))
        .unwrap_or(m.name.0)
}
/// About how wide a name is drawn at its boldest, in pixels. An M takes more than twice the room of a full stop.
fn width(name: &str) -> f64 {
    let letter = |c: char| match c {
        '.' | ' ' | 'i' | 'l' | 'I' => 3.5,
        '-' | '1' | 'r' | 't' | 'f' => 5.5,
        'M' | 'W' | 'Q' | 'O' | 'G' | 'm' | 'w' => 10.0,
        _ => 7.6,
    };
    name.chars().map(letter).sum()
}
fn pct(v: f64) -> String {
    [fixed(v * 100.0, 2).replace(',', "").as_str(), "%"].concat()
}

/// Numbered dots that would cover each other move just far enough apart for both numbers to show.
fn part(
    size: (f64, f64),
    picks: &[Dot],
    fx: &dyn Fn(f64) -> f64,
    fy: &dyn Fn(f64) -> f64,
) -> Vec<(&'static str, f64, f64)> {
    let mut moved = vec![];
    let mut spots: Vec<(f64, f64)> = vec![];
    for d in picks {
        let home = (fx(d.c) * size.0, fy(d.s) * size.1);
        let mut spot = home;
        for o in &spots {
            let (dx, dy) = (spot.0 - o.0, spot.1 - o.1);
            let away = dx.hypot(dy);
            if away >= 21.0 {
                continue;
            }
            let k = (21.0 - away) / if away == 0.0 { 1.0 } else { away };
            spot.0 += dx * k;
            spot.1 += if away == 0.0 { 21.0 } else { dy * k };
        }
        spots.push(spot);
        if spot != home {
            moved.push((d.m.id.0, (spot.0 - home.0).round(), (spot.1 - home.1).round()));
        }
    }
    moved
}
fn moved_by(moved: &[(&str, f64, f64)], id: &str) -> Option<(f64, f64)> {
    moved.iter().find(|m| m.0 == id).map(|m| (m.1, m.2))
}

/// Finds a free spot for each name, in order of importance. Names with no room stay off the chart.
#[allow(clippy::too_many_arguments)]
fn place(
    size: (f64, f64),
    moved: &[(&str, f64, f64)],
    large: &dyn Fn(&Dot) -> bool,
    order: &[Dot],
    all: &[Dot],
    best: &[Dot],
    rises: &[(Dot, f64, &str)],
    fx: &dyn Fn(f64) -> f64,
    fy: &dyn Fn(f64) -> f64,
) -> Vec<(&'static str, Spot)> {
    let x = |d: &Dot| fx(d.c) * size.0 + moved_by(moved, &d.m.id).map_or(0.0, |m| m.0);
    let y = |d: &Dot| fy(d.s) * size.1 + moved_by(moved, &d.m.id).map_or(0.0, |m| m.1);
    let mut taken: Vec<Box4> = vec![];
    for (i, d) in best.iter().enumerate() {
        let next = best.get(i + 1);
        let end = next.map_or(size.0, x);
        taken.push(Box4 {
            l: x(d),
            r: end,
            t: y(d) - 3.0,
            b: y(d) + 3.0,
        });
        if let Some(n) = next {
            taken.push(Box4 {
                l: end - 3.0,
                r: end + 3.0,
                t: y(n),
                b: y(d),
            });
        }
    }
    for (d, cost, _) in rises {
        taken.push(Box4 {
            l: x(d),
            r: fx(*cost) * size.0 + 7.0,
            t: y(d) - 5.0,
            b: y(d) + 5.0,
        });
    }
    let mut spots = vec![];
    for d in order {
        let width = width(short(d.m));
        let twin = all
            .iter()
            .any(|o| o.m.id != d.m.id && (x(o) - x(d)).hypot(y(o) - y(d)) < 3.0);
        let tries: Vec<[f64; 3]> = if twin {
            [TRIES[0], UNDER].into_iter().chain(TRIES).collect()
        } else {
            TRIES.to_vec()
        };
        for [near, dy, shift] in tries {
            // Names stand a little further off from numbered dots and from the chosen one, which wears a ring.
            let dx = near
                + if large(d) {
                    near.signum() * 5.0 * f64::from(u8::from(near != 0.0))
                } else {
                    0.0
                };
            // Above or below its dot, a name that would run off the right edge slides back inside.
            let dx = if shift == 0.0 && dy.abs() >= 14.0 {
                dx.min(size.0 - 2.0 - width - x(d))
            } else {
                dx
            };
            let l = x(d) + dx - shift * width;
            let b = Box4 {
                l,
                r: l + width,
                t: y(d) + dy - 8.0,
                b: y(d) + dy + 8.0,
            };
            let clear = b.l >= 2.0
                && b.r <= size.0 - 2.0
                && b.t >= 0.0
                && b.b <= size.1 - 2.0
                && !taken.iter().any(|t| b.l < t.r && b.r > t.l && b.t < t.b && b.b > t.t)
                && !all.iter().any(|o| {
                    o.m.id != d.m.id && x(o) > b.l - 7.0 && x(o) < b.r + 7.0 && y(o) > b.t - 5.0 && y(o) < b.b + 5.0
                });
            // A name closer to another number would read as that model's, so it's better left off.
            let gap = |o: &Dot| (b.l - x(o)).max(x(o) - b.r).max(0.0).hypot(y(d) + dy - y(o));
            let own = !large(d) || order.iter().all(|o| o.m.id == d.m.id || !large(o) || gap(d) <= gap(o));
            if !clear || !own {
                continue;
            }
            taken.push(b);
            // Offsets count from the dot's true place, so a name follows a number that was moved aside.
            let by = moved_by(moved, &d.m.id).unwrap_or((0.0, 0.0));
            spots.push((
                d.m.id.0,
                Spot {
                    x: dx + by.0,
                    y: dy + by.1,
                    shift,
                },
            ));
            break;
        }
    }
    spots
}

pub fn value_map(o: &Map) -> Html {
    let now_day = today();
    let day = if o.day.is_empty() { now_day } else { o.day };
    let dots: Vec<Dot> = active()
        .filter_map(|m| {
            let e = eff_at(m, o.effort)?;
            m.prices?;
            let c = if o.per_task {
                Some(e.task_cost)
            } else {
                sample_cost(m, day)
            }?;
            Some(Dot { m, c, s: e.index })
        })
        .collect();
    if dots.is_empty() {
        return html! {};
    }
    // Every dated price counts, so changing the date moves the dots and not the ruler.
    let costs: Vec<f64> = if o.per_task {
        dots.iter().map(|d| d.c).collect()
    } else {
        dots.iter()
            .flat_map(|d| price_days().into_iter().filter_map(|day| sample_cost(d.m, day)))
            .collect()
    };
    let high = ((dots.iter().map(|d| d.s).fold(55.0, f64::max) + 2.0) / 5.0).ceil() * 5.0;
    let low = if o.zoom {
        45.0
    } else {
        ((dots.iter().map(|d| d.s).fold(25.0, f64::min) - 4.0) / 5.0).floor() * 5.0
    };
    let from = (costs.iter().copied().fold(0.01, f64::min) / 1.6).log10();
    let to = (costs.iter().copied().fold(1.0, f64::max) * 1.7).log10();
    let fx = move |c: f64| (c.log10() - from) / (to - from);
    let fy = move |s: f64| (high - s) / (high - low);
    let shown: Vec<Dot> = dots
        .iter()
        .copied()
        .filter(|d| o.labs.is_none_or(|l| l.contains(&d.m.lab.0)) && d.s >= low)
        .collect();
    let best = frontier(&shown, |d| d.c, |d| d.s);
    let on_best = |d: &Dot| best.iter().any(|b| b.m.id == d.m.id);
    let rank = |d: &Dot| o.focus.iter().position(|id| *id == d.m.id.0).map(|i| i + 1);
    let selected = |d: &Dot| o.selected == Some(d.m.id.0);
    // Drawn last, so on top: the selected dot, then ranked ones, then the best-value line, then higher scores.
    let weight = |d: &Dot| {
        let when = |on: bool, w: f64| if on { w } else { 0.0 };
        when(selected(d), 1e4) + when(rank(d).is_some(), 1e3) + when(on_best(d), 1e2) + d.s
    };
    let mut order: Vec<Dot> = shown
        .iter()
        .copied()
        .filter(|d| o.focus.is_empty() || rank(d).is_some() || selected(d))
        .collect();
    rules::sort(&mut order, |a, b| weight(b).total_cmp(&weight(a)));
    let rises: Vec<(Dot, f64, &str)> = if o.per_task || day != now_day || !o.focus.is_empty() {
        vec![]
    } else {
        shown
            .iter()
            .filter_map(|d| {
                let later = d.m.prices?.0.iter().rfind(|p| p.from.0 > now_day)?;
                let cost = sample_cost(d.m, &later.from)?;
                (cost > d.c * 1.05).then_some((*d, cost, later.from.0))
            })
            .collect()
    };
    let large = |d: &Dot| selected(d) || (o.focus.len() > 1 && rank(d).is_some());
    let step = if high - low <= 30.0 { 5.0 } else { 10.0 };
    let mut picks: Vec<Dot> = if o.focus.len() > 1 {
        shown.iter().copied().filter(|d| rank(d).is_some()).collect()
    } else {
        vec![]
    };
    rules::sort(&mut picks, |a, b| {
        let k = |d: &_| rank(d);
        k(a).cmp(&k(b))
    });
    let (apart, apart_narrow) = (part(WIDE, &picks, &fx, &fy), part(NARROW, &picks, &fx, &fy));
    let wide = place(WIDE, &apart, &large, &order, &shown, &best, &rises, &fx, &fy);
    let narrow_order: Vec<Dot> = order
        .iter()
        .copied()
        .filter(|d| rank(d).is_some() || on_best(d) || selected(d))
        .collect();
    let narrow = place(
        NARROW,
        &apart_narrow,
        &large,
        &narrow_order,
        &shown,
        &best,
        &rises,
        &fx,
        &fy,
    );
    let rows: Vec<f64> = (0..((high - low) / step).round() as i32 - 1)
        .map(|i| low + f64::from(i + 1) * step)
        .collect();
    let columns: Vec<f64> = TICKS.into_iter().filter(|c| fx(*c) > 0.02 && fx(*c) < 0.98).collect();
    let now = shown.iter().find(|d| selected(d));
    let n1 = |v: f64| fixed(v * 1000.0, 1).replace(',', "");
    let mut line = String::new();
    for (i, d) in best.iter().enumerate() {
        line += &if i > 0 {
            ["H", &n1(fx(d.c)), "V", &n1(fy(d.s))].concat()
        } else {
            ["M", &n1(fx(d.c)), " ", &n1(fy(d.s))].concat()
        }
    }
    let tick = |c: f64| {
        if c < 0.01 {
            fixed(c, 3)
        } else if c < 1.0 {
            fixed(c, 2)
        } else {
            rules::words::trim(c)
        }
    };
    let unit = if o.per_task { "task" } else { "request" };
    html! {
        div.plate.value-map data-theme="dark" {
            div.vm-key {
                span { svg width="22" height="8" aria-hidden="true" { path d="M1 4h20" {} } "Best score at each price" }
                @if !rises.is_empty() { span { i.vm-ghost {} "Announced price rise" } }
            }
            // With picks, the map is one stop for the keyboard: a list of its models, moved through with the arrows.
            div.vm-field
                role=(if o.picks {"listbox"} else {"img"})
                aria-label="Intelligence Index plotted against API cost"
                tabindex=[o.picks.then_some("0")]
                aria-activedescendant=[o.picks.then(|| now.or(shown.first()).map(|d| say!("vm-", d.m.id.0))).flatten()]
                data-near=[o.picks.then_some("")] {
                @for s in &rows {
                    span.vm-row style={ "top:" (pct(fy(*s))) } {
                        @if !now.is_some_and(|n| (fy(n.s) - fy(*s)).abs() < 0.05) { (rules::words::trim(*s)) }
                    }
                }
                @for (i, c) in columns.iter().enumerate() {
                    @if !now.is_some_and(|n| (fx(n.c) - fx(*c)).abs() < 0.07) {
                        span class={ "vm-column" @if i % 2 == 1 { " is-extra" } } style={ "left:" (pct(fx(*c))) } {
                            "$"
                            (tick(*c))
                        }
                    }
                }
                svg.vm-lines viewBox="0 0 1000 1000" preserveAspectRatio="none" aria-hidden="true" {
                    @if best.len() > 1 {
                        path.vm-area d={ (line) "H1000V1000H" (n1(fx(best[0].c))) "Z" } {}
                        path.vm-best d={ (line) "H1000" } {}
                    }
                    @for (d, cost, _) in &rises {
                        path.vm-rise d={ "M" (n1(fx(d.c))) " " (n1(fy(d.s))) "H" (n1(fx(*cost))) } {}
                    }
                }
                @for (d, cost, from) in &rises {
                    i.vm-ghost
                        style={ "left:" (pct(fx(*cost))) ";top:" (pct(fy(d.s))) }
                        title={
                            (d.m.name.0)
                            " from "
                            (date(from).rsplit_once(' ').map_or(String::new(), |(a, _)| a.into()))
                            ": "
                            (price(*cost))
                            " per request"
                        } {}
                }
                @if let Some(n) = now {
                    b.vm-read.is-score style={ "top:" (pct(fy(n.s))) ";width:" (pct(fx(n.c))) } {
                        em { (fixed(n.s, 0)) }
                    }
                    b.vm-read.is-cost style={ "left:" (pct(fx(n.c))) ";top:" (pct(fy(n.s))) } { em { (price(n.c)) } }
                }
                @for d in &shown {
                    @let r = if o.focus.len() > 1 {rank(d)} else {None};
                    @let (w, nw) = (
                        wide.iter().find(|s| s.0 == d.m.id.0).map(|s| &s.1),
                        narrow.iter().find(|s| s.0 == d.m.id.0).map(|s| &s.1),
                    );
                    @let look = [
                        "vm-dot",
                        if on_best(d) { " is-best" } else { "" },
                        if selected(d) { " is-on" } else { "" },
                        if r.is_some() { " has-rank" } else { "" },
                        if !o.focus.is_empty() && rank(d).is_none() && !selected(d) {
                            " is-dim"
                        } else {
                            ""
                        },
                    ]
                    .concat();
                    @let z = match r {
                        Some(r) if !selected(d) && r < 20 => say!(";z-index:", rules::words::grouped((20 - r) as u64)),
                        _ => String::new(),
                    };
                    @let place = say!("left:", pct(fx(d.c)), ";top:", pct(fy(d.s)), ";--c:", lab_color(&d.m.lab), z);
                    @let (far, near) = (
                        moved_by(&apart, &d.m.id).unwrap_or((0.0, 0.0)),
                        moved_by(&apart_narrow, &d.m.id).unwrap_or((0.0, 0.0)),
                    );
                    @let inner = html! {
                        @if let Some(r) = r {
                            b
                                style={
                                    "--px:"
                                    (rules::words::trim(far.0))
                                    ";--py:"
                                    (rules::words::trim(far.1))
                                    ";--nx:"
                                    (rules::words::trim(near.0))
                                    ";--ny:"
                                    (rules::words::trim(near.1))
                                } {
                                (r)
                            }
                        }
                        @if w.is_some() || nw.is_some() {
                            @let t = rules::words::trim;
                            @let vars = [
                                w.map(|w| {
                                    say!(
                                        "--x:",
                                        t(w.x),
                                        ";--y:",
                                        t(w.y),
                                        ";--s:",
                                        t(-w.shift * 100.0),
                                        "%;"
                                    )
                                })
                                .unwrap_or_default(),
                                nw.map(|n| {
                                    say!(
                                        "--nx:",
                                        t(n.x),
                                        ";--ny:",
                                        t(n.y),
                                        ";--ns:",
                                        t(-n.shift * 100.0),
                                        "%;"
                                    )
                                })
                                .unwrap_or_default(),
                            ]
                            .concat();
                            span
                                aria-hidden="true"
                                class={ "vm-name" @if w.is_none() { " no-wide" } @if nw.is_none() { " no-narrow" } }
                                style=(vars) {
                                (short(d.m))
                            }
                        }
                    };
                    @if o.picks {
                        span
                            class=(look)
                            id={ "vm-" (d.m.id.0) }
                            role="option"
                            style=(place)
                            aria-selected=(if selected(d) {"true"} else {"false"})
                            data-set={ "model=" (d.m.id.0) }
                            data-x=(fixed(fx(d.c), 4))
                            data-y=(fixed(fy(d.s), 4))
                            aria-label={ (d.m.name.0) ": index " (fixed(d.s, 0)) ", " (price(d.c)) " per " (unit) } {
                            (inner)
                        }
                    } @else {
                        span class=(look) style=(place) { (inner) }
                    }
                }
            }
            p.vm-axis {
                span {
                    "↑ Intelligence Index ("
                    a href="https://artificialanalysis.ai/" target="_blank" rel="noopener noreferrer" {
                        "Artificial Analysis"
                    }
                    ")"
                }
                span {
                    (if o.per_task {"Cost per benchmark task"} else {"Cost to read 75,000 words and write 7,500"})
                    " →"
                }
            }
        }
    }
}
