//! Local against cloud (`/local/cost`): the same work priced on your own computer and through an API.
use crate::{
    bits::{address, encode, icon, settings, term},
    cost::{PRESETS, spread},
    frame::{Page, Section},
    icon::Icon,
    local_kit::{checked_line, local_brand, pct, usd},
    marks::cloud_mark,
};
use facts::{DATES, FITS, HARDWARE, Hardware, KWH_CENTS, MODELS, Model, ModelKind, OPEN_RATES};
use maud::{Html, html};
use rules::{
    cost::{Estimate, Work, estimate, in_words, money_in, monthly_in},
    local::gb,
    models::{price_days, retired},
    say, today,
    words::{ParseNumber, date, fixed, grouped, price},
};

fn api_models() -> impl Iterator<Item = &'static Model> {
    MODELS
        .iter()
        .filter(|m| m.kind == ModelKind::General && m.prices.is_some_and(|p| !p.is_empty()))
}
fn buyable() -> impl Iterator<Item = &'static Hardware> {
    HARDWARE.iter().filter(|h| h.offer.usd.is_some())
}
fn num(v: Option<&str>, d: f64, lo: f64, hi: f64) -> f64 {
    v.and_then(rules::words::ParseNumber::parse_number)
        .filter(|n| *n >= lo && *n <= hi && !t_empty(v))
        .unwrap_or(d)
}
fn t_empty(v: Option<&str>) -> bool {
    v.is_none_or(str::is_empty)
}
fn plain(v: f64) -> String {
    if v.fract() == 0.0 {
        (v as i64).to_string()
    } else {
        fixed(v, 4)
            .replace(',', "")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .into()
    }
}
fn grouped_n(v: f64) -> String {
    if v.fract() == 0.0 {
        grouped(v.abs() as u64)
    } else {
        fixed(v, 2).trim_end_matches('0').trim_end_matches('.').into()
    }
}

#[derive(Clone)]
pub struct Bill {
    pricing: Vec<(String, String)>,
    choices: Vec<&'static str>,
    sample: bool,
    pub input: f64,
    pub output: f64,
    pub req: f64,
    pub cloud: String,
    cin: Option<f64>,
    cout: Option<f64>,
    buy: bool,
    hw: &'static str,
    price: Option<f64>,
    watts: f64,
    idle: f64,
    on: bool,
    hrs: f64,
    tps: f64,
    kwh: f64,
    share: f64,
    model: Option<&'static str>,
    power: bool,
}
impl Bill {
    pub fn read(query: &str) -> Bill {
        let set = settings(query);
        let get = |k: &str| set.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str());
        let pricing: Vec<(String, String)> = set
            .iter()
            .filter(|(k, _)| {
                [
                    "date", "effort", "cache", "batch", "fast", "long", "cur", "fx", "choices",
                ]
                .contains(&k.as_str())
            })
            .cloned()
            .collect();
        let known = |id: &str| OPEN_RATES.iter().any(|r| r.id == id) || api_models().any(|m| m.id == id);
        let linked = get("cloud");
        let missing = linked.is_some_and(|l| l != "choose" && l != "custom" && !known(l));
        let choice_text = pricing
            .iter()
            .find(|(k, _)| k == "choices")
            .map(|(_, v)| v.clone())
            .or_else(|| missing.then(|| linked.unwrap_or("").to_string()))
            .unwrap_or_default();
        let mut choices: Vec<&'static str> = vec![];
        for id in choice_text.split(',').filter(|s| !s.is_empty()).take(4) {
            if let Some(m) = MODELS.iter().find(|m| m.id == id)
                && !choices.contains(&m.id.0)
            {
                choices.push(m.id.0);
            } else if !choices.contains(&id) {
                choices.push(String::from(id).leak());
            }
        }
        let mut b = Bill {
            pricing,
            choices,
            sample: get("example") == Some("1"),
            input: num(get("in"), 150_000.0, 0.0, 2e6),
            output: num(get("out"), 12000.0, 0.0, 2e6),
            req: num(get("req"), 1500.0, 0.0, 1e7),
            cloud: match linked {
                Some(c) if known(c) || c == "custom" => c.into(),
                Some(_) => "choose".into(),
                None => OPEN_RATES[0].id.0.into(),
            },
            cin: get("cin").and_then(rules::words::ParseNumber::parse_number),
            cout: get("cout").and_then(rules::words::ParseNumber::parse_number),
            buy: get("own") == Some("new"),
            hw: get("hw")
                .and_then(|id| buyable().find(|h| h.id == id))
                .map_or("framework-desktop-128", |h| h.id.0),
            price: get("price").and_then(rules::words::ParseNumber::parse_number),
            watts: num(get("w"), 150.0, 0.0, 5000.0),
            idle: num(get("idle"), 10.0, 0.0, 1000.0),
            on: get("on") == Some("1"),
            hrs: num(get("hrs"), 8.0, 1.0, 24.0),
            tps: num(get("tps"), 30.0, 0.1, 5000.0),
            kwh: num(get("kwh"), KWH_CENTS, 0.0, 200.0),
            share: num(get("share"), 0.0, 0.0, 100.0),
            model: get("model")
                .and_then(|id| FITS.iter().find(|m| m.id == id))
                .map(|m| m.id.0),
            power: false,
        };
        b.power = false;
        b
    }
    fn get(&self, k: &str) -> Option<&str> {
        self.pricing.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str())
    }
    fn day(&self) -> &'static str {
        self.get("date")
            .and_then(|d| price_days().into_iter().find(|x| *x == d))
            .unwrap_or(today())
    }
    fn date_ok(&self) -> bool {
        self.get("date").is_none_or(|d| price_days().contains(&d))
    }
    fn currency(&self) -> String {
        let c = self.get("cur").unwrap_or("").trim().to_ascii_uppercase();
        if c.is_empty() {
            "USD".into()
        } else {
            c.chars().take(6).collect()
        }
    }
    fn fx(&self) -> f64 {
        if self.currency() == "USD" {
            1.0
        } else {
            num(self.get("fx"), 1.0, f64::MIN_POSITIVE, 100_000.0).max(0.0001)
        }
    }
    pub fn query(&self) -> String {
        let mut q: Vec<String> = self
            .pricing
            .iter()
            .filter(|(k, _)| k != "choices")
            .map(|(k, v)| say!(k, "=", encode(v)))
            .collect();
        if !self.choices.is_empty() {
            q.push(say!("choices=", encode(&self.choices.join(","))));
        }
        if self.sample {
            q.push("example=1".into());
        }
        q.push(say!("in=", plain(self.input)));
        q.push(say!("out=", plain(self.output)));
        q.push(say!("req=", plain(self.req)));
        q.push(say!("cloud=", encode(&self.cloud)));
        if self.cloud == "custom" {
            if let Some(v) = self.cin {
                q.push(say!("cin=", plain(v)));
            }
            if let Some(v) = self.cout {
                q.push(say!("cout=", plain(v)));
            }
        }
        q.push(say!("own=", if self.buy { "new" } else { "have" }));
        if self.buy {
            q.push(say!("hw=", self.hw));
            if let Some(p) = self.price {
                q.push(say!("price=", plain(p)));
            }
        }
        q.push(say!("w=", plain(self.watts)));
        q.push(say!("idle=", plain(self.idle)));
        if self.on {
            q.push("on=1".into());
        }
        q.push(say!("hrs=", plain(self.hrs)));
        q.push(say!("tps=", plain(self.tps)));
        q.push(say!("kwh=", plain(self.kwh)));
        if self.share > 0.0 {
            q.push(say!("share=", plain(self.share)));
        }
        if let Some(m) = self.model {
            q.push(say!("model=", m));
        }
        q.join("&")
    }
    pub fn address(&self) -> String {
        address("/local/cost", &self.query())
    }
    pub fn change(&mut self, k: &str, v: &str) -> bool {
        let n = |lo: f64, hi: f64| v.parse_number().filter(|x| *x >= lo && *x <= hi);
        match k {
            "preset" => {
                if let Some(p) = v.parse::<usize>().ok().and_then(|i| PRESETS.get(i)) {
                    self.input = p.2;
                    self.output = p.3;
                    self.req = p.4;
                    self.sample = false;
                }
            }
            "in" => {
                if let Some(x) = n(0.0, 2e6) {
                    self.input = x;
                }
            }
            "out" => {
                if let Some(x) = n(0.0, 2e6) {
                    self.output = x;
                }
            }
            "req" => {
                if let Some(x) = n(0.0, 1e7) {
                    self.req = x;
                    self.sample = false;
                }
            }
            "cloud" => self.cloud = v.into(),
            "cin" => self.cin = n(0.0, 1e6),
            "cout" => self.cout = n(0.0, 1e6),
            "own" => self.buy = v == "new",
            "hw" => {
                if let Some(h) = buyable().find(|h| h.id == v) {
                    self.hw = h.id.0;
                    self.price = None;
                    if let Some(w) = h.watts {
                        self.watts = w.value;
                    }
                }
            }
            "price" => self.price = n(0.0, 1e7),
            "w" => {
                if let Some(x) = n(0.0, 5000.0) {
                    self.watts = x;
                }
            }
            "idle" => {
                if let Some(x) = n(0.0, 1000.0) {
                    self.idle = x;
                }
            }
            "on" => self.on = !self.on,
            "hrs" => {
                if let Some(x) = n(1.0, 24.0) {
                    self.hrs = x;
                }
            }
            "tps" => {
                if let Some(x) = n(0.1, 5000.0) {
                    self.tps = x;
                }
            }
            "kwh" => {
                if let Some(x) = n(0.0, 200.0) {
                    self.kwh = x;
                }
            }
            "share" => {
                if let Some(x) = n(0.0, 100.0) {
                    self.share = x;
                }
            }
            "power" => {
                self.power = !self.power;
                return false;
            }
            _ => return false,
        }
        true
    }
    fn work(&self) -> Work {
        Work {
            input: self.input,
            output: self.output,
            req: self.req,
            day: self.day(),
            cache: num(self.get("cache"), 0.0, 0.0, 100.0),
            batch: self.get("batch") == Some("1"),
            fast: self.get("fast") == Some("1"),
            long: self.get("long") == Some("1"),
        }
    }
}

fn unsupported(m: &Model, w: &Work, e: &Estimate) -> bool {
    let (cache, batch) = m.discounts.map_or((None, None), |d| (d.cache_read, d.batch));
    let tier = if w.fast { m.speed_tiers.first() } else { None };
    let _ = e;
    (w.cache > 0.0 && cache.is_none()) || (w.fast && tier.is_none()) || (w.batch && (tier.is_some() || batch.is_none()))
}

/// Total spent month by month. Where the lines cross, buying has paid off.
fn over_time(cloud: f64, local: f64, purchase: f64, break_even: Option<f64>, money: &dyn Fn(f64) -> String) -> Html {
    let span = match break_even {
        Some(b) => ((b * 1.7 / 12.0).ceil() * 12.0).clamp(12.0, 120.0),
        None if purchase > 0.0 => 60.0,
        None => 12.0,
    };
    let ends = [cloud * span, purchase + local * span];
    let top = ends[0].max(ends[1]).max(purchase) * 1.06;
    if top.is_nan() || top <= 0.0 {
        return html! {};
    }
    let y = |v: f64| 1.0 - v / top;
    let names = spread(&[y(ends[0]), y(ends[1])], 0.24);
    let meets = break_even.filter(|b| *b <= span);
    let word = |m: f64| {
        let m = m as u32;
        if !m.is_multiple_of(12) {
            say!(m.to_string(), " months")
        } else if m == 12 {
            "1 year".into()
        } else {
            say!((m / 12).to_string(), " years")
        }
    };
    let p = |v: f64| fixed(v * 1000.0, 1).replace(',', "");
    html! {
        div.over-time {
            div.over-field
                role="img"
                aria-label={
                    "Total cost after "
                    (word(span))
                    ": cloud "
                    (money(ends[0]))
                    ", local "
                    (money(ends[1]))
                    "."
                    @if let Some(b) = meets { " The totals meet after about " (fixed(b.ceil(), 0)) " months." }
                } {
                svg viewBox="0 0 1000 1000" preserveAspectRatio="none" aria-hidden="true" {
                    linearGradient #over-fade x1="0" x2="1" {
                        stop stop-color="#34d399" stop-opacity=".05" {}
                        stop offset="1" stop-color="#34d399" stop-opacity=".34" {}
                    }
                    @if let Some(b) = meets {
                        path.over-saved
                            style="fill:url(#over-fade)"
                            d={
                                "M"
                                (p(b / span))
                                " "
                                (p(y(cloud * b)))
                                "L1000 "
                                (p(y(ends[0])))
                                "V"
                                (p(y(ends[1])))
                                "Z"
                            } {}
                    }
                    path.over-cloud d={ "M0 1000L1000 " (p(y(ends[0]))) } {}
                    path.over-local d={ "M0 " (p(y(purchase))) "L1000 " (p(y(ends[1]))) } {}
                }
                @if let Some(b) = meets {
                    b.over-now style={ "left:" (pct(b / span)) ";top:" (pct(y(cloud * b))) } {}
                    i style={ "left:" (pct(b / span)) ";top:" (pct(y(cloud * b))) } {}
                }
                @for (i, name) in ["Cloud", "Local"].iter().enumerate() {
                    span.over-name style={ "top:" (pct(names[i])) } { strong { (money(ends[i])) } (name) }
                }
                span.over-x.is-start style="left:0" { "Today" }
                @if let Some(b) = meets {
                    @if b / span > 0.2 && b / span < 0.8 {
                        span.over-x.is-now style={ "left:" (pct(b / span)) } { (fixed(b.ceil(), 0)) " months" }
                    }
                }
                span.over-x style="left:100%" { (word(span)) }
            }
        }
    }
}

/// A number box with its label, its unit and its limits.
struct Field<'a> {
    label: Html,
    /// The setting it changes, as named in the address.
    key: &'a str,
    value: Option<f64>,
    step: &'a str,
    suffix: &'a str,
    /// Its name for screen readers, when the label isn't enough.
    name: Option<&'a str>,
    hint: Option<String>,
    min: &'a str,
    max: Option<&'a str>,
}

fn field(f: Field) -> Html {
    let Field {
        label,
        key,
        value,
        step,
        suffix,
        name,
        hint,
        min,
        max,
    } = f;
    let v = value.unwrap_or(f64::NAN);
    let body = html! {
        span.local-label { (label) @if let Some(h) = hint { small { (h) } } }
        span class={ "local-input" @if v >= 1000.0 { " is-grouped" } } {
            input
                type="number"
                inputmode="decimal"
                aria-label=[name]
                value=(value.map_or(String::new(), plain))
                min=(min)
                max=[max]
                step=(step)
                data-set=(key);
            @if v >= 1000.0 { b.field-shown aria-hidden="true" { (grouped_n(v)) } }
            @if !suffix.is_empty() { span.local-unit { (suffix) } }
        }
    };
    if name.is_some() {
        html! { div.local-field { (body) } }
    } else {
        html! { label.local-field { (body) } }
    }
}

pub fn view(b: &Bill) -> Html {
    let w = b.work();
    let (cur, fx) = (b.currency(), b.fx());
    let monthly = |v: f64| monthly_in(v * fx, &cur);
    let api = api_models().find(|m| m.id == b.cloud.as_str());
    let quoted = api.map(|m| (m, estimate(m, &w)));
    let rows: Vec<(&str, String, String, Option<f64>)> = b
        .choices
        .iter()
        .map(|id| {
            let m = api_models().find(|m| m.id == *id);
            let res = m.map(|m| estimate(m, &w));
            let reason = match (&m, &res) {
                (None, _) => "Model or rate no longer available".into(),
                _ if !b.date_ok() => "Pricing date unavailable".into(),
                (_, Some(Err(why))) => why.clone(),
                (Some(m), Some(Ok(e))) if unsupported(m, &w, e) => {
                    let n = e.notes.join(" · ");
                    if n.is_empty() {
                        "Pricing option unavailable".into()
                    } else {
                        n
                    }
                }
                _ => String::new(),
            };
            (
                *id,
                m.map_or(id.to_string(), |m| m.name.0.into()),
                reason,
                res.and_then(std::result::Result::ok).map(|e| e.cost),
            )
        })
        .collect();
    let flat = if b.cloud == "custom" {
        b.cin.zip(b.cout)
    } else {
        OPEN_RATES
            .iter()
            .find(|r| r.id == b.cloud.as_str())
            .map(|r| (r.input, r.output))
    };
    let problem: Option<String> = if b.cloud == "choose" {
        Some("No cloud price selected. Choose an available model to compare.".into())
    } else if b.sample {
        Some("Enter your monthly request count. One sample request does not establish monthly usage.".into())
    } else if api.is_some() && !b.date_ok() {
        Some("This pricing date is unavailable. Choose a supported date in the API calculator.".into())
    } else {
        match &quoted {
            Some((_, Err(why))) => Some(why.clone()),
            Some((m, Ok(e))) if unsupported(m, &w, e) => {
                Some("Change the unavailable pricing option in the API calculator before comparing savings.".into())
            }
            None if flat.is_none() => Some("Add a cloud price to compare.".into()),
            _ => None,
        }
    };
    let per_request = if problem.is_some() {
        None
    } else {
        match &quoted {
            Some((_, Ok(e))) => Some(e.cost),
            _ => flat.map(|(i, o)| (b.input * i + b.output * o) / 1e6),
        }
    };
    let hw = buyable().find(|h| h.id == b.hw).unwrap_or(&HARDWARE[0]);
    let purchase = if b.buy {
        b.price.unwrap_or(hw.offer.usd.unwrap_or(0.0))
    } else {
        0.0
    };
    let share = b.share / 100.0;
    let api_full = per_request.map(|p| p * b.req);
    let api_left = api_full.map(|a| a * share);
    let local_out = b.output * b.req * (1.0 - share);
    let active = local_out / b.tps / 3600.0;
    let available = b.hrs * 30.0;
    let limited = active > available;
    let run = active.min(available);
    let idle_h = if b.on { (720.0 - run).max(0.0) } else { 0.0 };
    let kwh_used = (b.watts * run + b.idle * idle_h) / 1000.0;
    let energy = kwh_used * b.kwh / 100.0;
    let local = api_left.map(|l| energy + l);
    let savings = if limited {
        None
    } else {
        api_full.zip(local).map(|(a, l)| a - l)
    };
    let break_even = (b.buy && purchase > 0.0)
        .then_some(())
        .and(savings.filter(|s| *s > 0.0))
        .map(|s| purchase / s);
    let mut back: Vec<String> = b
        .pricing
        .iter()
        .filter(|(k, _)| k != "choices")
        .map(|(k, v)| say!(k, "=", encode(v)))
        .collect();
    if !b.choices.is_empty() {
        back.push(say!("m=", encode(&b.choices.join(","))));
    } else if let Some(a) = api {
        back.push(say!("m=", a.id.0));
    }
    back.push(say!("in=", plain(b.input)));
    back.push(say!("out=", plain(b.output)));
    back.push(say!("req=", plain(b.req)));
    if b.sample {
        back.push("example=1".into());
    }
    let pressed = |on: bool| if on { "true" } else { "false" };
    let model_name = b
        .model
        .and_then(|id| FITS.iter().find(|m| m.id == id))
        .map(|m| m.name.0);
    html! {
        section.page-hero {
            div.container {
                h1.page-title { "Local vs cloud: what does it cost?" }
                p.local-answer {
                    "Already own the computer? Compare its electricity use with your API bill. If you’re buying "
                    "hardware, include the purchase price to see when you might break even."
                }
                @if rows.len() > 1 {
                    a.text-link.cloud-jump href="#cloud-options" { "View " (rows.len()) " cloud estimates ↓" }
                }
            }
        }
        div.container {
            section.local-cost-grid aria-label="Cost comparison" {
                div.local-cost-inputs {
                    div {
                        h2 { "What will it do?" }
                        div.filter-group role="group" aria-label="Workload presets" {
                            @for (i, p) in PRESETS.iter().enumerate() {
                                button.chip
                                    type="button"
                                    aria-pressed=(pressed(p.2 == b.input && p.3 == b.output && p.4 == b.req))
                                    data-set={ "preset=" (i) } {
                                    (p.0)
                                }
                            }
                        }
                        (field(
                            Field {
                                label: html! {"Each request reads"},
                                key: "in",
                                value: Some(b.input),
                                step: "1",
                                suffix: "tokens",
                                name: Some("Input tokens per request"),
                                hint: Some(in_words(b.input)),
                                min: "0",
                                max: Some("2000000"),
                            },
                        ))
                        (field(
                            Field {
                                label: html! {"And writes"},
                                key: "out",
                                value: Some(b.output),
                                step: "1",
                                suffix: "tokens",
                                name: Some("Output tokens per request"),
                                hint: Some(in_words(b.output)),
                                min: "0",
                                max: Some("2000000"),
                            },
                        ))
                        (field(
                            Field {
                                label: html! {"Requests a month"},
                                key: "req",
                                value: (!b.sample).then_some(b.req),
                                step: "1",
                                suffix: "",
                                name: None,
                                hint: None,
                                min: "0",
                                max: Some("10000000"),
                            },
                        ))
                    }
                    div {
                        h2 { "What would you use in the cloud?" }
                        select.select-pill data-set="cloud" aria-label="Cloud price to compare with" {
                            @if b.cloud == "choose" {
                                option value="choose" disabled selected { "Choose a cloud model" }
                            }
                            @if !b.choices.is_empty() {
                                optgroup label="Your selected models" {
                                    @for m in api_models().filter(|m| b.choices.contains(&m.id.0)) {
                                        option value=(m.id.0) selected[b.cloud == m.id.0] { (m.name.0) }
                                    }
                                }
                            }
                            optgroup
                                label={
                                    "Same open model through an API ("
                                    (date(&DATES.open_rates).rsplit_once(' ').map_or(String::new(), |(a, _)| a.into()))
                                    ")"
                                } {
                                @for r in OPEN_RATES.iter() {
                                    option value=(r.id.0) selected[b.cloud == r.id.0] {
                                        (r.name.0)
                                        ": "
                                        (price(r.input))
                                        " in / "
                                        (price(r.output))
                                        " out"
                                    }
                                }
                            }
                            optgroup label="A different model (a proxy, not like for like)" {
                                @for m in api_models().filter(|m| {
                                    !b.choices.contains(&m.id.0) && (!retired(m, today()) || m.id == b.cloud.as_str())
                                }) {
                                    option value=(m.id.0) selected[b.cloud == m.id.0] {
                                        (m.name.0)
                                        " ("
                                        (m.lab.0)
                                        " API)"
                                    }
                                }
                            }
                            option value="custom" selected[b.cloud == "custom"] { "Enter my own price" }
                        }
                        @if b.cloud == "custom" {
                            div.local-field-grid {
                                (field(
                                    Field {
                                        label: html! {"Input, $ per 1M tokens"},
                                        key: "cin",
                                        value: b.cin,
                                        step: "0.01",
                                        suffix: "",
                                        name: None,
                                        hint: None,
                                        min: "0",
                                        max: None,
                                    },
                                ))
                                (field(
                                    Field {
                                        label: html! {"Output, $ per 1M tokens"},
                                        key: "cout",
                                        value: b.cout,
                                        step: "0.01",
                                        suffix: "",
                                        name: None,
                                        hint: None,
                                        min: "0",
                                        max: None,
                                    },
                                ))
                            }
                        }
                        @if b.cloud.starts_with("or-") {
                            p.local-hint.local-via {
                                (local_brand(cloud_mark("OpenRouter"), "OpenRouter"))
                                span {
                                    @if model_name.is_none()
                                        || OPEN_RATES
                                            .iter()
                                            .find(|r| r.id == b.cloud.as_str())
                                            .is_some_and(|r| Some(r.model.0) == b.model)
                                    {
                                        "price for the same open model"
                                    } @else {
                                        "price for a similar open model: "
                                        (model_name.unwrap_or(""))
                                        " has no OpenRouter price"
                                    }
                                }
                            }
                        }
                        @if api.is_some() {
                            p.local-hint {
                                "This is a different model from the one you’d run locally, so treat it as a proxy."
                            }
                        }
                        label.local-field {
                            span.local-label { "Share still sent to the cloud " small { (plain(b.share)) "%" } }
                            input.atelier-range
                                type="range"
                                min="0"
                                max="100"
                                step="5"
                                value=(plain(b.share))
                                style={ "--at:" (fixed(share, 2)) }
                                data-set="share"
                                aria-valuetext={ (plain(b.share)) "% stays in the cloud" };
                        }
                    }
                    div {
                        h2 { "Which computer would run it?" }
                        div.directory-order role="group" aria-label="Hardware" {
                            button type="button" aria-pressed=(pressed(!b.buy)) data-set="own=have" {
                                "I already own it"
                            }
                            button type="button" aria-pressed=(pressed(b.buy)) data-set="own=new" { "I’d buy new" }
                        }
                        @if b.buy {
                            select.select-pill data-set="hw" aria-label="Hardware to buy" {
                                @for h in buyable() {
                                    option value=(h.id.0) selected[h.id == b.hw] {
                                        (h.name.0)
                                        ": "
                                        (usd(h.offer.usd.unwrap_or(0.0)))
                                    }
                                }
                            }
                            (field(
                                Field {
                                    label: html! {"Purchase price, US$"},
                                    key: "price",
                                    value: Some(b.price.unwrap_or(hw.offer.usd.unwrap_or(0.0))),
                                    step: "10",
                                    suffix: "",
                                    name: None,
                                    hint: None,
                                    min: "0",
                                    max: None,
                                },
                            ))
                        }
                        details.local-power data-full open[b.power] {
                            summary data-set="power=" {
                                span {
                                    "Speed, power and electricity"
                                    small {
                                        (plain(b.tps))
                                        " tokens/s, "
                                        (plain(b.watts))
                                        " W, "
                                        (plain(b.kwh))
                                        "¢/kWh"
                                    }
                                }
                                (icon(Icon::ChevronDown, 19))
                            }
                            div.local-field-grid {
                                (field(Field {
                                    label: term("decode", "Writing speed"),
                                    key: "tps",
                                    value: Some(b.tps),
                                    step: "1",
                                    suffix: "tokens/s",
                                    name: Some("Speed, tokens per second"),
                                    hint: None,
                                    min: "0.1",
                                    max: None,
                                }))
                                (field(
                                    Field {
                                        label: html! {"Hours it can run a day"},
                                        key: "hrs",
                                        value: Some(b.hrs),
                                        step: "1",
                                        suffix: "",
                                        name: None,
                                        hint: None,
                                        min: "1",
                                        max: Some("24"),
                                    },
                                ))
                                (field(
                                    Field {
                                        label: html! {"Power while working"},
                                        key: "w",
                                        value: Some(b.watts),
                                        step: "1",
                                        suffix: "W",
                                        name: None,
                                        hint: None,
                                        min: "0",
                                        max: None,
                                    },
                                ))
                                (field(
                                    Field {
                                        label: html! {"Power when idle"},
                                        key: "idle",
                                        value: Some(b.idle),
                                        step: "1",
                                        suffix: "W",
                                        name: None,
                                        hint: None,
                                        min: "0",
                                        max: None,
                                    },
                                ))
                                (field(
                                    Field {
                                        label: html! {"Electricity"},
                                        key: "kwh",
                                        value: Some(b.kwh),
                                        step: "0.5",
                                        suffix: "¢/kWh",
                                        name: None,
                                        hint: None,
                                        min: "0",
                                        max: None,
                                    },
                                ))
                            }
                            label.local-check {
                                input type="checkbox" checked[b.on] data-set="on=";
                                " It stays on all month (count idle power)"
                            }
                            p.local-hint {
                                "Electricity defaults to "
                                (plain(KWH_CENTS))
                                "¢/kWh, "
                                a
                                    href=(facts::local_source("eia-steo").map_or("", |s| s.url.0))
                                    target="_blank"
                                    rel="noopener noreferrer" {
                                    "EIA’s 2026 US average"
                                }
                                ". Use your own bill’s rate."
                            }
                        }
                    }
                    @if let (Some(a), Some(l)) = (api_full, local) {
                        p.local-cost-live aria-hidden="true" {
                            span { "Cloud " strong { (monthly(a)) } }
                            span { "Local " strong { (monthly(l)) } }
                        }
                    }
                }
                div.local-cost-result aria-live="polite" {
                    div.plate {
                        @if !rows.is_empty() {
                            div
                                #cloud-options
                                .cloud-options
                                tabindex="-1"
                                role="group"
                                aria-label="Selected cloud models" {
                                h2 { (if b.sample {"Cost per sample request"} else {"Cloud cost per month"}) }
                                p {
                                    (grouped_n(b.input))
                                    " input and "
                                    (grouped_n(b.output))
                                    " output tokens per request, "
                                    @if b.sample { "1 sample" } @else { (grouped_n(b.req)) " requests a month" }
                                }
                                @for (id, name, reason, cost) in &rows {
                                    button
                                        type="button"
                                        aria-pressed=(pressed(b.cloud == *id))
                                        disabled[!reason.is_empty()]
                                        data-set={ "cloud=" (id) } {
                                        (name)
                                        strong {
                                            @if !reason.is_empty() {
                                                (reason)
                                            } @else if b.sample {
                                                (money_in(cost.unwrap_or(0.0) * fx, &cur))
                                                " / request"
                                            } @else {
                                                (monthly(cost.unwrap_or(0.0) * b.req))
                                                " / month"
                                            }
                                        }
                                        @if reason.is_empty() && !b.sample && !limited {
                                            small {
                                                (if b.share > 0.0 {"Local + cloud"} else {"Local"})
                                                ": "
                                                (monthly(energy + cost.unwrap_or(0.0) * b.req * share))
                                                " / month"
                                            }
                                        }
                                    }
                                }
                                @if !b.sample && limited {
                                    p { "Increase the available hours or reduce the workload to compare local costs." }
                                }
                                p {
                                    "Choose a model for the breakdown. These estimates compare costs only. Output "
                                    "quality can vary."
                                }
                            }
                        }
                        h2 { "Estimated monthly cost" }
                        @if cur != "USD" {
                            p {
                                "Monthly figures in "
                                (cur)
                                " at "
                                (plain(fx))
                                " per USD. Hardware and electricity inputs use US prices."
                            }
                        }
                        @if let Some((m, e)) = &quoted {
                            @let notes = e.as_ref().map_or(String::new(), |e| e.notes.join(". "));
                            p {
                                (m.name.0)
                                ", "
                                (if b.date_ok() {date(b.day())} else {"unknown pricing date".into()})
                                ". "
                                (if notes.is_empty() {"Standard pricing".to_string()} else {notes})
                                "."
                            }
                        }
                        @if api.is_none()
                            && flat.is_some()
                            && ["cache", "batch", "fast", "long"].iter().any(|k| {
                                b.get(k)
                                    .and_then(rules::words::ParseNumber::parse_number)
                                    .unwrap_or(0.0)
                                    != 0.0
                            })
                        {
                            p { "Flat rates exclude API cache, batch and speed adjustments." }
                        }
                        @match (per_request, api_full, local) {
                            (Some(_), Some(a), Some(l)) => {
                                div.local-cost-kpis {
                                    div { small { "All in the cloud" } b.mono { (monthly(a)) } }
                                    div {
                                        small {
                                            (if b.share > 0.0 {"Local + remaining cloud"} else {"Running it locally"})
                                        }
                                        b.mono { (monthly(l)) }
                                    }
                                }
                                p.local-cost-basis {
                                    "This estimate assumes "
                                    strong { (plain(b.tps)) " tokens/s" }
                                    " at "
                                    strong { (plain(b.watts)) " W" }
                                    " and "
                                    (plain(b.kwh))
                                    "¢/kWh. Adjust speed and power to match your computer."
                                }
                                // A sample request says nothing about a month, so the verdict waits for a monthly
                                // volume.
                                @if b.sample {
                                    p.local-cost-basis {
                                        "These figures are for one sample request. Enter requests a month to see which "
                                        "costs less."
                                    }
                                }
                                @if !limited && !b.sample {
                                    @let s = savings.unwrap_or(0.0);
                                    p.local-cost-verdict {
                                        @if s > 0.005 {
                                            "You could save about "
                                            (monthly(s))
                                            " a month."
                                        } @else if s < -0.005 {
                                            "You could pay about "
                                            (monthly(-s))
                                            " more a month."
                                        } @else {
                                            "About the same each month."
                                        }
                                    }
                                    (over_time(a, l, purchase, break_even, &monthly))
                                    @if b.buy {
                                        p.local-cost-breakeven {
                                            @match break_even {
                                                Some(be) => {
                                                    "You could recover the "
                                                    (usd(purchase))
                                                    " in about "
                                                    (grouped(be.ceil() as u64))
                                                    " months"
                                                    @if be / 12.0 >= 2.0 { " (" (fixed(be / 12.0, 1)) " years)" }
                                                    "."
                                                },
                                                None => "No break-even at these inputs.",
                                            }
                                        }
                                    }
                                }
                                @if limited {
                                    p.local-cost-warn {
                                        "Capacity-limited: at "
                                        (plain(b.tps))
                                        " tokens/s it needs about "
                                        (grouped(active.round() as u64))
                                        " hours a month, but you allowed "
                                        (grouped_n(available))
                                        ". Only about "
                                        (fixed(available / active * 100.0, 0))
                                        "% of the local share gets done."
                                    }
                                }
                            },
                            _ => p.local-cost-empty { (problem.clone().unwrap_or_default()) },
                        }
                        button.btn.local-cost-share type="button" data-do="share" {
                            (icon(Icon::Share2, 15))
                            " Share these inputs"
                        }
                    }
                    @if let (Some(p), Some(a)) = (per_request, api_full) {
                        details.local-tech data-full {
                            summary { "Show the maths" @if cur != "USD" { " (USD before conversion)" } }
                            ol.local-maths {
                                li {
                                    "Tokens: "
                                    (grouped_n((b.input * b.req / 1e6 * 100.0).round() / 100.0))
                                    "M in and "
                                    (grouped_n((b.output * b.req / 1e6 * 100.0).round() / 100.0))
                                    "M out a month."
                                }
                                li {
                                    "Cloud: "
                                    (grouped_n(b.req))
                                    " requests × "
                                    (price(p))
                                    " per request ≈ "
                                    (price(a))
                                    "."
                                }
                                @if b.share > 0.0 {
                                    li {
                                        "Kept in the cloud: "
                                        (plain(b.share))
                                        "% of that = "
                                        (price(api_left.unwrap_or(0.0)))
                                        "."
                                    }
                                }
                                li {
                                    "Local writing time: "
                                    (grouped(local_out.round() as u64))
                                    " output tokens ÷ "
                                    (plain(b.tps))
                                    " tokens/s ≈ "
                                    (grouped_n((active * 10.0).round() / 10.0))
                                    " hours. Reading the prompt ("
                                    (term("prefill", "prefill"))
                                    ") is left out, so real time is longer."
                                }
                                li {
                                    "Energy: ("
                                    (plain(b.watts))
                                    " W × "
                                    (grouped_n((run * 10.0).round() / 10.0))
                                    " h"
                                    @if b.on {
                                        " + "
                                        (plain(b.idle))
                                        " W × "
                                        (grouped(idle_h.round() as u64))
                                        " h idle"
                                    }
                                    ") = "
                                    (grouped_n((kwh_used * 10.0).round() / 10.0))
                                    " kWh × "
                                    (plain(b.kwh))
                                    "¢ = "
                                    (price(energy))
                                    "."
                                }
                                @if let (true, Some(be)) = (b.buy, break_even) {
                                    li {
                                        "Break-even: "
                                        (usd(purchase))
                                        " ÷ "
                                        (price(savings.unwrap_or(0.0)))
                                        " a month ≈ "
                                        (grouped(be.ceil() as u64))
                                        " months."
                                    }
                                }
                            }
                            p.local-hint {
                                "Not included: tax, shipping, resale value, maintenance, your time, and whether the "
                                "local model does the job as well. "
                                @if api.is_some() {
                                    "API prices use the same rules as the API calculator."
                                } @else if b.cloud == "custom" {
                                    "Using your own USD prices."
                                } @else {
                                    "Cloud rates from "
                                    a
                                        href=(facts::local_source("openrouter-models").map_or("", |s| s.url.0))
                                        target="_blank"
                                        rel="noopener noreferrer" {
                                        "OpenRouter"
                                    }
                                    ", "
                                    (date(&DATES.open_rates))
                                    "."
                                }
                            }
                        }
                    }
                    a.text-link href={ "/cost?" (back.join("&")) } {
                        "Compare every API model’s cost "
                        (icon(Icon::ArrowRight, 14))
                    }
                    (checked_line())
                }
            }
        }
    }
}

pub fn page() -> Page {
    Page {
        path: "/local/cost".into(),
        title: "Local AI vs cloud API cost".into(),
        description: "Price the same AI workload on your own hardware and through a cloud API: electricity, purchase \
            price, break-even and when local can’t keep up."
            .into(),
        section: Section::Local,
        active: "",
        styles: &["controls", "local", "local-cost", "lines"],
        terms: &["decode", "prefill"],
        tool: Some("localcost"),
        body: html! { div data-tool="localcost" { (view(&Bill::read(""))) } },
    }
}
pub fn _unused() -> f64 {
    gb(1.0).len() as f64
}
