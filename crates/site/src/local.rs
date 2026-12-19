//! "What AI can I run on my computer?" at `/local`.
use crate::{
    bits::{address, encode, icon, settings, term},
    icon::Icon,
};
use facts::{CHIPS, Chip, Device, FITS, LocalTask, PRESETS, Preset, RUNS, Runtime};
use maud::{Html, html};
use rules::words::ParseNumber;
use rules::{
    local::{
        AGENT_LENGTH, Fit, LENGTHS, Machine, Pace, SIZES, Verdict, Want, cloud_twin, gb, length, rank, runtime_name,
        score_of, speed, unlock, usable_run,
    },
    order, say,
    words::{date, fixed},
};

const DEVICES: [(Device, &str, &str, &str, &str, &str); 4] = [
    (Device::Mac, "Mac", "Apple silicon", "laptop", "Mac", "Pick your Mac"),
    (
        Device::Gpu,
        "PC with a graphics card",
        "NVIDIA, AMD or Intel",
        "card",
        "graphics card",
        "Pick your graphics card",
    ),
    (
        Device::Shared,
        "PC with shared graphics",
        "e.g. Ryzen AI Max, DGX Spark",
        "mini",
        "PC with shared graphics",
        "Pick your computer",
    ),
    (
        Device::Cpu,
        "No graphics card",
        "Runs on the processor",
        "tower",
        "computer with no graphics card",
        "",
    ),
];
const TASKS: [(LocalTask, &str, &str); 6] = [
    (LocalTask::Chat, "Chat", "chat"),
    (LocalTask::Documents, "Documents", "working with documents"),
    (LocalTask::Coding, "Coding", "coding"),
    (LocalTask::Vision, "Images in", "reading images"),
    (LocalTask::Agents, "Agents", "running agents"),
    (LocalTask::Automation, "Automation", "automating tasks"),
];
const SHOWN: usize = 3;

/// What the visitor has told us. The address holds all of it except the parts marked "on screen only".
#[derive(Clone)]
pub struct Local {
    pc: Machine,
    want: Want,
    linux: bool,
    chip: Option<&'static Chip>,
    /// Still the example, until they set something about their own computer.
    example: bool,
    /// On screen only.
    custom: bool,
    panel: bool,
    more: bool,
    all: bool,
    note: Option<String>,
}

impl Local {
    pub fn read(query: &str) -> Local {
        let set = settings(query);
        let get = |key: &str| set.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str());
        let preset = get("hw").and_then(|id| PRESETS.iter().find(|p| p.id == id));
        let device = preset
            .map(|p| p.device)
            .or(get("pc").and_then(Device::from_word))
            .unwrap_or(Device::Mac);
        let gb = preset
            .map(|p| p.gb)
            .or(get("mem")
                .and_then(|n| n.parse().ok())
                .filter(|n| (2..=2048).contains(n))
                .map(|n: u32| n.into()))
            .unwrap_or(16.0);
        let reserve = get("res")
            .and_then(rules::words::ParseNumber::parse_number)
            .filter(|n| (0.0..1000.0).contains(n));
        let runtime = get("rt").and_then(Runtime::from_word);
        let ctx = get("ctx")
            .and_then(|n| n.parse().ok())
            .filter(|n| LENGTHS.contains(n))
            .unwrap_or(LENGTHS[0]);
        Local {
            want: Want {
                task: get("task").and_then(LocalTask::from_word).unwrap_or(LocalTask::Chat),
                ctx,
                runtime,
            },
            linux: get("os") == Some("linux") && device != Device::Mac,
            chip: get("chip")
                .filter(|_| device == Device::Mac && preset.is_none())
                .and_then(|id| CHIPS.iter().find(|c| c.id == id)),
            example: get("example") == Some("1") || !["pc", "mem", "hw"].iter().any(|k| get(k).is_some()),
            custom: !SIZES.iter().any(|s| f64::from(*s) == gb),
            panel: false,
            more: ctx != LENGTHS[0] || runtime.is_some() || reserve.is_some(),
            all: false,
            note: None,
            pc: Machine {
                device,
                gb,
                reserve,
                preset,
            },
        }
    }
    pub fn machine(&self) -> Machine {
        self.pc
    }
    pub fn task(&self) -> LocalTask {
        self.want.task
    }
    pub fn is_example(&self) -> bool {
        self.example
    }
    /// The words for this computer: "16 GB Mac".
    pub fn words(&self) -> String {
        if let Some(p) = self.pc.preset {
            p.name.0.into()
        } else {
            say!(
                gb(self.pc.gb),
                " GB ",
                match self.pc.device {
                    Device::Mac => "Mac",
                    Device::Gpu => "graphics card",
                    Device::Shared => "PC with shared graphics",
                    Device::Cpu => "PC",
                }
            )
        }
    }
    fn os(&self) -> &'static str {
        if self.pc.device == Device::Mac {
            "mac"
        } else if self.linux {
            "linux"
        } else {
            "windows"
        }
    }
    pub fn query(&self) -> String {
        let mut q = say!(
            "pc=",
            self.pc.device.word(),
            "&mem=",
            gb(self.pc.gb).replace(',', ""),
            "&task=",
            self.want.task.word(),
            "&os=",
            self.os()
        );
        if self.example {
            q += "&example=1";
        }
        if self.want.ctx != LENGTHS[0] {
            q += &say!("&ctx=", self.want.ctx.to_string());
        }
        if let Some(r) = self.want.runtime {
            q += &say!("&rt=", r.word());
        }
        if let Some(p) = self.pc.preset {
            q += &say!("&hw=", p.id.0);
        }
        if let Some(r) = self.pc.reserve {
            q += &say!("&res=", gb(r));
        }
        if let Some(c) = self.chip {
            q += &say!("&chip=", c.id.0);
        }
        q
    }
    fn untouched(&self) -> bool {
        self.example
            && self.want.task == LocalTask::Chat
            && self.want.ctx == LENGTHS[0]
            && self.want.runtime.is_none()
            && self.pc.gb == 16.0
            && self.pc.device == Device::Mac
    }
    pub fn address(&self) -> String {
        if self.untouched() {
            "/local".into()
        } else {
            address("/local", &self.query())
        }
    }
    /// Worth remembering once they've told us about their own computer.
    pub fn saved(&self) -> Option<String> {
        (!self.example).then(|| self.query())
    }

    fn change_device(&mut self, device: Device) {
        self.pc.device = device;
        self.pc.preset = None;
        if device != Device::Mac {
            self.chip = None;
        }
        self.note = match self.want.runtime {
            Some(Runtime::Mlx) if device != Device::Mac => {
                Some("MLX runs on Macs only, so the app is back to “Any app”.".into())
            }
            Some(Runtime::Vllm) if device == Device::Mac => {
                Some("vLLM doesn’t run on Macs, so the app is back to “Any app”.".into())
            }
            _ => None,
        };
        if self.note.is_some() {
            self.want.runtime = None;
        }
    }
    /// One change from the visitor. True when it changed the answer, not only what's on screen.
    pub fn change(&mut self, key: &str, value: &str) -> bool {
        let before = self.clone();
        match key {
            "filters" => {
                self.panel = value == "open";
                return false;
            }
            "more" => {
                self.more = !self.more;
                return false;
            }
            "all" => {
                self.all = !self.all;
                return false;
            }
            "custom" => {
                self.custom = true;
                self.pc.preset = None;
                return false;
            }
            "task" => self.want.task = LocalTask::from_word(value).unwrap_or(LocalTask::Chat),
            "ctx" => self.want.ctx = value.parse().ok().filter(|n| LENGTHS.contains(n)).unwrap_or(LENGTHS[0]),
            "rt" => self.want.runtime = Runtime::from_word(value),
            _ => {
                match key {
                    "pc" => {
                        if let Some(d) = Device::from_word(value) {
                            self.change_device(d);
                        }
                    }
                    "mem" | "typed" => match value.parse::<u32>() {
                        Ok(n) if (2..=2048).contains(&n) => {
                            self.pc.gb = n.into();
                            self.pc.preset = None;
                            self.custom = key == "typed";
                        }
                        _ => return false,
                    },
                    "hw" => match PRESETS.iter().find(|p| p.id == value) {
                        Some(p) => {
                            self.change_device(p.device);
                            self.pc.preset = Some(p);
                            self.chip = None;
                            self.pc.gb = p.gb;
                            self.custom = !SIZES.iter().any(|s| f64::from(*s) == p.gb);
                        }
                        None => self.pc.preset = None,
                    },
                    "chip" => self.chip = CHIPS.iter().find(|c| c.id == value),
                    "os" => self.linux = value == "linux",
                    "res" => self.pc.reserve = value.parse_number().filter(|n| *n >= 0.0 && *n < self.pc.gb),
                    _ => return false,
                }
                self.example = false;
            }
        }
        self.all = self.all && key != "task";
        if key == "mem" || key == "typed" {
            let (was, now) = (before.passing().len(), self.passing().len());
            if was == now {
                self.note = None;
            } else {
                self.note = Some(say!(
                    "Changing memory from ",
                    gb(before.pc.gb),
                    " to ",
                    gb(self.pc.gb),
                    " GB ",
                    if now > was { "adds " } else { "removes " },
                    was.abs_diff(now).to_string(),
                    if was.abs_diff(now) == 1 { " match." } else { " matches." }
                ));
            }
        } else if key != "pc" && key != "hw" {
            self.note = None;
        }
        true
    }

    /// Agents are checked at the length agent apps need, even when a shorter one is set.
    pub fn asked(&self) -> Want {
        Want {
            ctx: if self.want.task == LocalTask::Agents {
                self.want.ctx.max(AGENT_LENGTH)
            } else {
                self.want.ctx
            },
            ..self.want
        }
    }
    pub fn bandwidth(&self) -> Option<f64> {
        self.pc.preset.and_then(|p| p.bandwidth).or(self.chip.map(|c| c.gbs))
    }
    fn passing(&self) -> Vec<Verdict> {
        self.sort(rank(&self.pc, &self.asked()))
    }
    /// Keeps what fits. When speed is known, a slow model doesn't lead: among equals, quicker ones come first.
    fn sort(&self, all: Vec<Verdict>) -> Vec<Verdict> {
        let mut list: Vec<Verdict> = all.into_iter().filter(|v| v.fit.passes() && v.suits).collect();
        let Some(bandwidth) = self.bandwidth() else { return list };
        let slow = |v: &Verdict| {
            v.run
                .map(|r| r.decode_tps)
                .or_else(|| speed(v.model, v.build?, Some(bandwidth)).map(|s| s.middle()))
                .is_some_and(|t| Pace::of(t) == Pace::Slow)
        };
        order(&mut list, |a, b| (a.fit, slow(a)) < (b.fit, slow(b)));
        list
    }
}

/// A maker's mark, painted in the site's ink.
fn maker(lab: &str) -> Html {
    let (mark, wide) = match lab {
        "Moonshot AI" => ("moonshot", false),
        "Tencent" => ("tencent", false),
        "DeepSeek" => ("deepseek", false),
        "Z.ai" => ("zai", false),
        "Xiaomi" => ("xiaomi", false),
        "inclusionAI" => ("ling", false),
        "MiniMax" => ("minimax", false),
        "Qwen" => ("qwen", false),
        "StepFun" => ("stepfun", false),
        "Mistral AI" => ("mistral", false),
        "Meta" => ("meta", false),
        "Reflection AI" => ("reflection", true),
        "NVIDIA" => ("nvidia", false),
        "OpenAI" => ("openai", false),
        "Google" => ("google", false),
        "Amazon" => ("amazon", false),
        "Thinking Machines" => ("thinkingmachines", true),
        _ => ("", false),
    };
    html! {
        span.local-brand {
            span class={ "brand-tile local-mark xs" @if wide { " is-wide" } } aria-hidden="true" {
                @if mark.is_empty() {
                    span.local-mark-initials { (lab.chars().next().unwrap_or('?')) }
                } @else {
                    i.local-mark-img style={ "--mark:url(/local-marks/" (mark) ".svg)" } {}
                }
            }
            span { (lab) }
        }
    }
}
fn badge(f: Fit) -> Html {
    html! {
        span
            class={
                "pill fit-badge"
                (match f {
                    Fit::Verified | Fit::Estimated => " pill-emerald",
                    Fit::Tight | Fit::Exceeds => " pill-amber",
                    Fit::Unknown => " pill-sky",
                    Fit::Setup => "",
                })
            } {
            (f.label())
        }
    }
}

/// A computer's memory as stacked layers, each as tall as its share. `key` names its shading, which must be
/// unique on the page: a page that draws several, some hidden, would otherwise shade them all from the first.
pub fn stack_art(key: &str, installed: f64, usable: f64, model: Option<&str>, need: f64) -> Html {
    const CX: f64 = 92.0;
    const A: f64 = 78.0;
    const B: f64 = 36.0;
    const BASE: f64 = 226.0;
    let used = need.min(usable);
    let mut z = 0.0;
    let parts: Vec<_> = [
        ("stone", (installed - usable).max(0.0), "Kept for the system"),
        ("jade", used, model.unwrap_or("")),
        ("glass", (usable - used).max(0.0), "Free"),
    ]
    .into_iter()
    .filter(|p| p.1 > 0.0)
    .map(|(tone, size, name)| {
        let from = z;
        z += size / installed * 150.0;
        (tone, size, name, from, z)
    })
    .collect();
    let n = |v: f64| fixed(v, 1);
    let mut last = BASE + 60.0;
    html! {
        figure.stack {
            svg
                viewBox="8 34 356 238"
                role="img"
                aria-label={
                    (gb(installed))
                    " GB of memory: "
                    @for (i, p) in parts.iter().enumerate() { @if i > 0 { ", " } (p.2) " " (gb(p.1)) " GB" }
                } {
                radialGradient id={ "shade-" (key) } {
                    stop offset=".45" stop-color="#000" stop-opacity=".3" {}
                    stop offset="1" stop-color="#000" stop-opacity="0" {}
                }
                linearGradient id={ "light-" (key) } {
                    stop stop-color="#000" stop-opacity=".14" {}
                    stop offset=".7" stop-color="#fff" stop-opacity="0" {}
                    stop offset="1" stop-color="#fff" stop-opacity=".3" {}
                }
                ellipse
                    cx=(n(CX))
                    cy=(n(BASE + 22.0))
                    rx=(n(A + 26.0))
                    ry=(n(B + 14.0))
                    fill={ "url(#shade-" (key) ")" } {}
                @for (i, (tone, _, _, from, to)) in parts.iter().enumerate() {
                    @let (lo, hi) = (
                        BASE - from,
                        BASE - (from + 1.0).max(to - if i + 1 < parts.len() { 4.0 } else { 0.0 }),
                    );
                    @let side = say!(
                        "M",
                        n(CX - A),
                        " ",
                        n(hi),
                        "L",
                        n(CX),
                        " ",
                        n(hi + B),
                        "V",
                        n(lo + B),
                        "L",
                        n(CX - A),
                        " ",
                        n(lo),
                        "Z"
                    );
                    g class={ "slab slab-" (tone) } {
                        path fill="var(--l)" d=(side) {}
                        path
                            fill="var(--r)"
                            d={
                                "M"
                                (n(CX + A))
                                " "
                                (n(hi))
                                "L"
                                (n(CX))
                                " "
                                (n(hi + B))
                                "V"
                                (n(lo + B))
                                "L"
                                (n(CX + A))
                                " "
                                (n(lo))
                                "Z"
                            } {}
                        path
                            fill="var(--t)"
                            d={
                                "M"
                                (n(CX))
                                " "
                                (n(hi - B))
                                "L"
                                (n(CX + A))
                                " "
                                (n(hi))
                                "L"
                                (n(CX))
                                " "
                                (n(hi + B))
                                "L"
                                (n(CX - A))
                                " "
                                (n(hi))
                                "Z"
                            } {}
                        @if *tone != "glass" {
                            path fill={ "url(#light-" (key) ")" } d=(side) {}
                            path
                                fill="none"
                                stroke="#fff"
                                stroke-opacity=".7"
                                stroke-width="1.4"
                                d={
                                    "M"
                                    (n(CX - A))
                                    " "
                                    (n(hi))
                                    "L"
                                    (n(CX))
                                    " "
                                    (n(hi + B))
                                    "L"
                                    (n(CX + A))
                                    " "
                                    (n(hi))
                                    "M"
                                    (n(CX))
                                    " "
                                    (n(hi + B))
                                    "V"
                                    (n(lo + B))
                                } {}
                        }
                    }
                }
                @for (tone, size, name, from, to) in &parts {
                    @let mid = BASE + B / 2.0 - (from + to) / 2.0;
                    @let lines = wrap(name);
                    @let y = {last = mid.min(last - 44.0 - (lines.len() - 1) as f64 * 16.0); last};
                    g {
                        path
                            fill="none"
                            stroke="var(--border-strong)"
                            d={
                                "M"
                                (n(CX + A + 5.0))
                                " "
                                (n(mid))
                                "H"
                                (n(CX + A + 14.0))
                                "L"
                                (n(CX + A + 24.0))
                                " "
                                (n(y))
                                "h8"
                            } {}
                        text.slab-gb x=(n(CX + A + 38.0)) y=(n(y - 2.0)) {
                            @if *tone == "jade" { "~" }
                            (gb(*size))
                            " GB"
                        }
                        @for (i, line) in lines.iter().enumerate() {
                            text x=(n(CX + A + 38.0)) y=(n(y + 15.0 + i as f64 * 16.0)) { (line) }
                        }
                    }
                }
            }
        }
    }
}
/// Long names take two lines. A note in brackets is left to the page.
fn wrap(name: &str) -> Vec<&str> {
    let text = name.split(" (").next().unwrap_or(name);
    match (text.len() > 22).then(|| text[..22].rfind(' ')).flatten() {
        Some(at) => vec![&text[..at], &text[at + 1..]],
        None => vec![text],
    }
}

/// Everything that changes with the visitor's computer.
pub fn view(s: &Local) -> Html {
    let want = s.asked();
    let all = rank(&s.pc, &want);
    let usable = s.pc.usable();
    let rest: Vec<(Fit, bool, bool)> = all
        .iter()
        .filter(|v| !(v.fit.passes() && v.suits))
        .map(|v| (v.fit, v.suits, v.range.is_some()))
        .collect();
    let smallest = all
        .iter()
        .filter(|v| v.suits)
        .filter_map(|v| v.range)
        .map(|r| r.0)
        .fold(f64::MAX, f64::min);
    let gap = all.iter().filter(|v| v.suits).all(|v| v.range.is_none());
    let passing = s.sort(all);
    let count = match passing.len() {
        0 => "No good fits".into(),
        1 => "One good fit".into(),
        2 => "Two good fits".into(),
        3 => "Three good fits".into(),
        n => say!(n.to_string(), " good fits"),
    };
    let device = DEVICES.iter().find(|d| d.0 == s.pc.device).unwrap_or(&DEVICES[0]);
    let words =
        s.pc.preset
            .map_or_else(|| say!(gb(s.pc.gb), " GB ", device.4), |p| p.name.0.into());
    let (_, label, phrase) = TASKS.iter().find(|t| t.0 == s.want.task).unwrap_or(&TASKS[0]);
    let shorter = s.want.ctx != LENGTHS[0]
        && s.want.task != LocalTask::Agents
        && passing.len() < SHOWN
        && Local {
            want: Want {
                ctx: LENGTHS[0],
                ..s.want
            },
            ..s.clone()
        }
        .passing()
        .len()
            > passing.len();
    let query = s.query();
    html! {
        section.page-hero aria-labelledby="h1" {
            div.container.local-open {
                div {
                    h1.page-title #h1 { "What AI can I run on my computer?" }
                    p.page-lead { "Pick your computer and how much memory it has." }
                }
                (picker(s))
                (stack_art(
                    "mine",
                    s.pc.gb,
                    usable,
                    passing.first().map(|v| v.model.name.0),
                    passing.first().and_then(|v| v.range).map_or(0.0, |r| r.1),
                ))
            }
        }
        section.workbench-wrap.local-workbench aria-labelledby="fitH" {
            div.container {
                div.mobile-sum-bar {
                    div.mobile-sum-text { strong { (count) } span { (words) " · " (label) } }
                    button.btn.btn-primary.btn-sm type="button" data-set="filters=open" aria-expanded=(s.panel) {
                        (icon(Icon::SlidersHorizontal, 14))
                        " Change"
                    }
                }
                div
                    class={ "criteria-rail-backdrop" @if s.panel { " is-open" } }
                    data-set="filters="
                    aria-hidden="true" {}
                div.split-workbench {
                    (rail(s, device.5, passing.len(), &query))
                    div.results-stage {
                        div.results-bar {
                            div aria-live="polite" {
                                h2 #fitH tabindex="-1" { (count) }
                                p {
                                    (if s.example {"An example for "} else {"For "})
                                    (phrase)
                                    " on a "
                                    (words)
                                    ", with about "
                                    (gb(usable))
                                    "\u{a0}GB usable. "
                                    @if want.ctx != LENGTHS[0] {
                                        (length(want.ctx))
                                        " context"
                                        @if want.ctx != s.want.ctx { ", the minimum agent apps need" }
                                        ". "
                                    }
                                    @if let Some(n) = &s.note { (n) " " }
                                    @if let Some(r) = s.want.runtime { (runtime_name(r)) " only." }
                                }
                            }
                        }
                        @if s.want.task == LocalTask::Agents {
                            p.local-task-hint {
                                "Agents call tools over many steps. Every model listed has "
                                (term("tool-calling", "tool calling"))
                                " built in; 4B-class models are left out because they lose track in long sessions. "
                                a href={ "/local/setup?os=" (s.os()) "&from=" (encode(&query)) "#openclaw-ollama" } {
                                    "Set up OpenClaw or Hermes Agent"
                                }
                                "."
                            }
                        }
                        @if s.want.task == LocalTask::Automation {
                            p.local-task-hint {
                                "For workflows that call tools, like n8n or Home Assistant. Every model listed has "
                                (term("tool-calling", "tool calling"))
                                " built in, and small models are fine for single steps."
                            }
                        }
                        @if passing.is_empty() {
                            (empty(s, usable, smallest, gap, shorter))
                        } @else {
                            div.local-fit-list role="list" {
                                @for (i, v) in passing.iter().take(if s.all {usize::MAX} else {SHOWN}).enumerate() {
                                    (card(s, v, i == 0, &query, want))
                                }
                            }
                        }
                        @if passing.len() > SHOWN {
                            button.btn.local-seeall type="button" data-set="all" aria-expanded=(s.all) {
                                @if s.all { "Show the top 3" } @else { "See all fits (" (passing.len()) ")" }
                            }
                        }
                        @if let Some((size, more)) = unlock(&s.pc, &want) {
                            p.local-unlock {
                                strong { "With " (size) " GB" }
                                " you could also run "
                                @for (i, m) in more.iter().take(2).enumerate() {
                                    @if i > 0 { " and " }
                                    a href={ "/local/models/" (m.id.0) "?" (query) } { (m.name.0) }
                                }
                                @if more.len() > 2 { " and " (more.len() - 2) " more" }
                                ". "
                                a.text-link
                                    href={
                                        "/local/hardware?model="
                                        (more[0].id.0)
                                        @if s.pc.device == Device::Gpu { "&view=gpu" }
                                    } {
                                    "Hardware that runs "
                                    (more[0].name.0)
                                    " "
                                    (icon(Icon::ArrowRight, 13))
                                }
                            }
                        }
                        @if shorter && !passing.is_empty() {
                            p.local-note {
                                "More models fit at a shorter context. "
                                button.link-btn type="button" data-set="ctx=8192" { "Try 8K" }
                            }
                        }
                        (hidden(&rest, phrase))
                        div.sheet-legend {
                            span {
                                "Fit is an estimate from download size and published memory figures, not a test on "
                                "your machine. "
                                a href="/methods#local-ai" { "How we judge fit" }
                            }
                            span.mono.local-checked {
                                "Research checked "
                                (date(&facts::DATES.local))
                                ". US prices before tax."
                            }
                        }
                    }
                }
            }
        }
    }
}

fn picker(s: &Local) -> Html {
    html! {
        div.local-picker {
            div.local-devices role="group" aria-label="Your computer" {
                @for (d, label, sub, art, ..) in DEVICES {
                    button type="button" data-set={ "pc=" (d.word()) } aria-pressed=(d == s.pc.device) {
                        img.device-art
                            src=(crate::local_kit::drawing(art))
                            width="480"
                            height="368"
                            alt=""
                            decoding="async"
                            fetchpriority="low";
                        span { strong { (label) } small { (sub) } }
                    }
                }
            }
            div.local-memory {
                p #mem {
                    @if s.pc.device == Device::Gpu {
                        "How much "
                        (term("vram", "graphics memory"))
                        "?"
                    } @else {
                        "How much memory?"
                    }
                    " "
                    b { (gb(s.pc.gb)) " GB" }
                }
                div.local-mem-grid role="group" aria-labelledby="mem" {
                    @for n in SIZES {
                        button
                            type="button"
                            data-set={ "mem=" (n) }
                            aria-pressed=(!s.custom && s.pc.gb == f64::from(n)) {
                            (n)
                        }
                    }
                    button type="button" data-set="custom=" aria-pressed=(s.custom) { "Other" }
                }
                @if s.custom {
                    label.custom-budget-inline {
                        input
                            type="number"
                            inputmode="numeric"
                            data-set="typed"
                            data-focus
                            min="2"
                            max="2048"
                            value=(gb(s.pc.gb).replace(',', ""))
                            aria-label={
                                (if s.pc.device == Device::Gpu {"Graphics memory (VRAM)"} else {"Memory (RAM)"})
                                " in GB"
                            };
                        span.local-unit { "GB" }
                    }
                }
                details.local-notsure {
                    summary { (icon(Icon::CircleQuestionMark, 14)) " I’m not sure what I have" }
                    dl {
                        dt { "Mac" }
                        dd { "Apple menu → About This Mac. The “Memory” line is the number to pick." }
                        dt { "Windows" }
                        dd {
                            "Press Ctrl+Shift+Esc → Performance → GPU. “Dedicated GPU memory” is your graphics card’s "
                            "VRAM. If you only see “Shared GPU memory”, choose shared graphics and use the Memory "
                            "tab’s total."
                        }
                        dt { "Linux" }
                        dd {
                            "Run "
                            code { "nvidia-smi" }
                            " for an NVIDIA card’s memory, or "
                            code { "free -h" }
                            " for system memory."
                        }
                    }
                }
            }
        }
    }
}

fn rail(s: &Local, pick: &str, fits: usize, query: &str) -> Html {
    let here: Vec<&Preset> = PRESETS.iter().filter(|p| p.device == s.pc.device).collect();
    let mac = s.pc.device == Device::Mac;
    html! {
        aside
            class={ "criteria-rail local-rail" @if s.panel { " is-mobile-open" } }
            aria-label="Your computer"
            role=[s.panel.then_some("dialog")]
            aria-modal=[s.panel.then_some("true")] {
            div.rail-mobile-head {
                strong { "Your computer" }
                button.icon-btn type="button" data-set="filters=" aria-label="Close" { (icon(Icon::X, 16)) }
            }
            // On phones the sheet covers the page's own picker, so the computer and its memory can be changed here too.
            div.rail-group.rail-group-full.rail-phone-only {
                div.filter-group role="group" aria-label="Kind of computer" {
                    @for (d, label, ..) in DEVICES {
                        button.chip type="button" data-set={ "pc=" (d.word()) } aria-pressed=(d == s.pc.device) {
                            (label)
                        }
                    }
                }
                span.rail-label #mem-sheet {
                    (if s.pc.device == Device::Gpu {"Graphics memory"} else {"Memory"})
                    ": "
                    (gb(s.pc.gb))
                    " GB"
                }
                div.filter-group role="group" aria-labelledby="mem-sheet" {
                    @for n in SIZES {
                        button.chip
                            type="button"
                            data-set={ "mem=" (n) }
                            aria-pressed=(!s.custom && s.pc.gb == f64::from(n)) {
                            (n)
                        }
                    }
                }
            }
            div.rail-group.rail-group-full {
                span.rail-label { "Your exact computer, for a closer estimate" }
                @if !mac {
                    label.local-field {
                        span.rail-label { "Operating system" }
                        select.select-pill data-set="os" {
                            option value="windows" selected[!s.linux] { "Windows" }
                            option value="linux" selected[s.linux] { "Linux" }
                        }
                    }
                }
                @if !here.is_empty() && !pick.is_empty() {
                    label.local-preset {
                        span.sr-only { (pick) }
                        select.select-pill data-set="hw" {
                            option value="" selected[s.pc.preset.is_none()] { (pick) "…" }
                            @for p in &here {
                                option value=(p.id.0) selected[s.pc.preset.is_some_and(|x| x.id == p.id)] { (p.name.0) }
                            }
                        }
                    }
                }
                @if let Some(p) = s.pc.preset {
                    div.local-preset-chip {
                        span { "Using " strong { (p.name.0) } }
                        button.link-btn type="button" data-set="hw=" aria-label={ "Stop using " (p.name.0) } { "Clear" }
                    }
                }
                @if mac && s.pc.preset.is_none() {
                    label.local-field {
                        span.rail-label { "Chip, for a speed estimate" }
                        select.select-pill data-set="chip" {
                            option value="" selected[s.chip.is_none()] { "Not sure / skip" }
                            @for c in CHIPS {
                                option value=(c.id.0) selected[s.chip.is_some_and(|x| x.id == c.id)] { (c.name.0) }
                            }
                        }
                    }
                }
            }
            div.rail-group {
                div.rail-label-row { span.rail-label #use { "What will you use it for?" } }
                div.must-grid-2col role="group" aria-labelledby="use" {
                    @for (t, label, _) in TASKS {
                        button.must-toggle-btn
                            type="button"
                            data-set={ "task=" (t.word()) }
                            aria-pressed=(t == s.want.task) {
                            span { (label) }
                        }
                    }
                }
            }
            div.rail-group.rail-group-full {
                button.local-more-btn type="button" data-set="more" aria-expanded=(s.more) {
                    "Advanced settings "
                    (icon(Icon::ChevronDown, 14))
                }
                @if s.more {
                    div.local-more {
                        div.rail-label-row {
                            span.rail-label #ctx { (term("context-window", "Context")) }
                            span.mono.local-rail-value { (length(s.want.ctx)) " tokens" }
                        }
                        div.filter-group role="group" aria-labelledby="ctx" {
                            @for n in LENGTHS {
                                button.chip type="button" data-set={ "ctx=" (n) } aria-pressed=(n == s.want.ctx) {
                                    (length(n))
                                }
                            }
                        }
                        p.local-hint { "8K suits a chat. Long documents need more, and more memory." }
                        label.local-field {
                            span.rail-label { "App or engine" }
                            select.select-pill data-set="rt" {
                                option value="" selected[s.want.runtime.is_none()] { "Any app" }
                                @for r in Runtime::ALL .iter() .filter(|r| runs_on(**r, mac)) {
                                    option value=(r.word()) selected[s.want.runtime == Some(*r)] {
                                        (runtime_name(*r))
                                        @if *r == Runtime::Mlx { " (Mac)" }
                                    }
                                }
                            }
                        }
                        label.local-field {
                            span.rail-label { "Kept by the system (GB)" }
                            input.select-pill
                                type="number"
                                inputmode="decimal"
                                data-set="res"
                                min="0"
                                max=(gb(s.pc.gb).replace(',', ""))
                                step="any"
                                placeholder={ "About " (gb(s.pc.gb - Machine {reserve: None, ..s.pc}.usable())) }
                                value=[s.pc.reserve.map(gb)];
                        }
                    }
                }
            }
            div.rail-group.rail-group-full {
                button.btn.btn-sm.is-wide type="button" data-do="copy" data-copy={ "/local?" (query) } {
                    (icon(Icon::Share2, 13))
                    " Share this result"
                }
            }
            div.rail-mobile-apply {
                button.btn.btn-primary type="button" data-set="filters=" data-goto="fitH" {
                    "Show "
                    (fits)
                    (if fits == 1 {" good fit"} else {" good fits"})
                }
            }
        }
    }
}

/// MLX runs only on a Mac, and vLLM never does.
fn runs_on(r: Runtime, mac: bool) -> bool {
    match r {
        Runtime::Mlx => mac,
        Runtime::Vllm => !mac,
        _ => true,
    }
}

fn card(s: &Local, v: &Verdict, lead: bool, query: &str, want: Want) -> Html {
    let Some(b) = v.build else { return html! {} };
    let (usable, (low, high)) = (s.pc.usable(), v.range.unwrap_or((0.0, 0.0)));
    let bandwidth = s.bandwidth();
    let est = speed(v.model, b, bandwidth);
    let pace = v
        .run
        .map(|r| Pace::of(r.decode_tps))
        .or(est.as_ref().map(|e| Pace::of(e.middle())));
    let setup = say!(
        "/local/setup?model=",
        v.model.id.0,
        "&build=",
        encode(&b.id),
        "&os=",
        s.os(),
        "&from=",
        encode(query)
    );
    let mut cost = say!(
        "/local/cost?own=have&cloud=",
        cloud_twin(v.model),
        "&model=",
        v.model.id.0
    );
    if let Some(e) = &est {
        cost += &say!("&tps=", gb((e.middle() + 0.5).floor()));
    }
    if let Some(w) = s.pc.preset.and_then(|p| p.watts) {
        cost += &say!("&w=", gb(w).replace(',', ""));
    }
    let others: Vec<_> = if v.run.is_some() {
        vec![]
    } else {
        RUNS.iter().filter(|r| r.build == b.id && usable_run(r)).collect()
    };
    html! {
        div class={ "local-fit-card" @if lead { " is-lead" } } role="listitem" data-key=(v.model.id.0) {
            div.local-fit-top {
                div {
                    @if lead { span.local-best { "First to try" } }
                    h3.display {
                        a href={ "/local/models/" (v.model.id.0) "?" (query) "&build=" (encode(&b.id)) } {
                            (v.model.name.0)
                        }
                    }
                    p.local-fit-use { (maker(&v.model.lab)) span { (v.model.good_for.0) } }
                }
                (badge(v.fit))
            }
            @if lead { p.local-fit-why { (why_first(v, s)) } }
            p.local-fit-headline {
                @match v.fit {
                    Fit::Verified => "Runs on this exact setup in a published test.",
                    Fit::Tight => "Fits, with little to spare. Close other apps first.",
                    _ => { "Fits with about " (gb((usable - high).max(0.0).floor())) " GB to spare." },
                }
            }
            div.local-fit-meta {
                span {
                    small { "Memory while running" }
                    b.mono { (gb(low)) "–" (gb(high)) " GB" }
                    @if high <= usable && usable > 0.0 {
                        span
                            class={
                                "fit-meter "
                                (match v.fit {Fit::Verified => "verified", Fit::Tight => "tight", _ => "estimated"})
                            }
                            role="meter"
                            aria-label="Upper memory estimate"
                            aria-valuemin="0"
                            aria-valuemax=(gb(usable))
                            aria-valuenow=(gb(high))
                            aria-valuetext={ (gb(high)) " of " (gb(usable)) " GB usable" } {
                            span style={ "width:" (fixed(100.0 * high / usable, 1)) "%" } {}
                        }
                    }
                }
                span {
                    small { (if b.ollama_tag.is_some() {"In Ollama"} else {"Download"}) }
                    b.local-cmd-inline {
                        @if let Some(t) = b.ollama_tag {
                            code { (t.0) }
                            button.local-copy-cmd
                                type="button"
                                data-do="copy"
                                data-copy={ "ollama run " (t.0) }
                                aria-label={ "Copy ollama run " (t.0) } {
                                (icon(Icon::Copy, 12))
                            }
                        } @else {
                            (b.label.0)
                        }
                    }
                }
                span {
                    small { "Speed" @if v.run.is_some() { ", measured" } @else if est.is_some() { ", estimated" } }
                    @if let Some(p) = pace {
                        b class={ "local-speed is-" (p.word()) } title=(p.feels()) { (p.label()) }
                    } @else {
                        b.local-speed-none { "Add your chip or device" }
                    }
                }
            }
            @if let Some(m) = b.vendor_min { p.local-fit-vendor { (m.text.0) ": a starting point, not a guarantee." } }
            div.local-fit-actions {
                a.btn.btn-primary.btn-sm href=(setup) { "Set it up " (icon(Icon::ArrowRight, 13)) }
                a.btn.btn-ghost.btn-sm href=(cost) { "Cost vs cloud" }
                details.local-tech {
                    summary { "Technical details" }
                    dl {
                        dt { "Why" }
                        dd { (v.reason(&s.pc, &want)) }
                        dt { "Build" }
                        dd {
                            (b.label.0)
                            @if let Some(r) = b.repo {
                                " · "
                                a href=(r.0) target="_blank" rel="noopener noreferrer" { "download page" }
                            }
                            @if let Some(d) = b.download_gb { " · " (gb(d)) " GB download" }
                        }
                        dt { "Your memory" }
                        dd { "About " (gb(usable)) " GB usable: " (s.pc.why()) "." }
                        dt { "Estimate" }
                        dd { ul { @for a in v.assumptions(&want) { li { (a) } } } }
                        dt { "Speed" }
                        dd {
                            @if let Some(r) = v.run {
                                (gb(r.decode_tps))
                                " tokens/s measured on this exact setup ("
                                (r.runtime.0)
                                ")."
                            } @else if let Some(e) = &est {
                                "About "
                                (e.words())
                                " on "
                                (s.pc.preset.map_or_else(
                                    || say!("an ", s.chip.map_or("", |c| c.name.0)),
                                    |p| p.name.0.into(),
                                ))
                                ", "
                                (Pace::of(e.middle()).feels())
                                ". Estimated from its "
                                (gb(bandwidth.unwrap_or(0.0)))
                                " GB/s memory bandwidth and the "
                                (gb(e.per_token))
                                " GB read per token"
                                @if e.experts { " (only the active experts)" }
                                ". Not measured."
                            } @else {
                                "Pick your device, or your Mac’s chip, for a speed estimate. No measured speed for "
                                "this setup."
                            }
                            @if !others.is_empty() {
                                " Reported elsewhere: "
                                @for (i, r) in others.iter().enumerate() {
                                    @if i > 0 { ", " }
                                    (gb(r.decode_tps))
                                    " tok/s on "
                                    (r.hardware.replace('-', " "))
                                }
                                "."
                            }
                        }
                    }
                    @if !b.sources.is_empty() {
                        p.local-sources {
                            "Sources: "
                            @for (i, x) in b.sources.into_iter().enumerate() {
                                @if i > 0 { " · " }
                                a href=(x.url.0) target="_blank" rel="noopener noreferrer" { (x.title.0) }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Why the rest aren't shown, in plain counts.
fn hidden(rest: &[(Fit, bool, bool)], phrase: &str) -> Html {
    let n = |test: &dyn Fn(&(Fit, bool, bool)) -> bool| rest.iter().filter(|r| test(r)).count();
    let line = |n: usize, one: &str, many: &str, end: &str| {
        (n > 0).then(|| say!(n.to_string(), " ", if n == 1 { one } else { many }, " ", end))
    };
    let all: Vec<String> = [
        line(
            n(&|r| r.1 && (r.0 == Fit::Exceeds || r.0 == Fit::Setup && r.2)),
            "needs",
            "need",
            "more memory",
        ),
        line(
            n(&|r| r.1 && r.0 == Fit::Setup && !r.2),
            "needs",
            "need",
            "a different app or setup",
        ),
        line(
            n(&|r| r.1 && r.0 == Fit::Unknown),
            "lacks",
            "lack",
            "the evidence to judge",
        ),
        line(n(&|r| !r.1), "isn’t", "aren’t", &say!("suited to ", phrase)),
    ]
    .into_iter()
    .flatten()
    .collect();
    html! {
        div.not-shown-callout {
            strong { "Not shown:" }
            " "
            (if all.is_empty() {"nothing".into()} else {all.join(" · ")})
            ". "
            a.text-link href="/local/models" { "Browse all " (FITS.len()) " models " (icon(Icon::ArrowRight, 13)) }
        }
    }
}

fn empty(s: &Local, usable: f64, smallest: f64, gap: bool, shorter: bool) -> Html {
    html! {
        div.local-empty {
            h3.display { "No supported match" }
            @if gap {
                p {
                    "We need more information about these builds. "
                    @if let Some(r) = s.want.runtime {
                        "We don’t have "
                        (runtime_name(r))
                        " builds traced for these models yet. Try “Any app” under Advanced settings."
                    } @else if s.want.task == LocalTask::Vision {
                        "Image input needs a vision projector, and its size isn’t published for most builds."
                    } @else {
                        "The builds that would suit this aren’t traced yet."
                    }
                }
            } @else {
                p {
                    "Nothing in our catalog fits in about "
                    (gb(usable))
                    " GB usable."
                    @if smallest < f64::MAX { " The smallest option for this needs about " (gb(smallest)) " GB." }
                }
            }
            @if shorter {
                p {
                    "A shorter context would fit more. "
                    button.link-btn type="button" data-set="ctx=8192" { "Use 8K" }
                }
            }
            a.text-link href="/local/hardware" { "See what hardware would fit " (icon(Icon::ArrowRight, 13)) }
        }
    }
}

/// Why the first pick comes first, in the order the list is ranked.
fn why_first(v: &Verdict, s: &Local) -> String {
    let passing = s.passing();
    let phrase = TASKS.iter().find(|t| t.0 == s.want.task).map_or("this", |t| t.2);
    if v.fit == Fit::Verified {
        return "First because a published test ran this exact build on this computer.".into();
    }
    let room = if v.fit == Fit::Tight {
        "it fits, just"
    } else {
        "it fits with room to spare"
    };
    let higher = passing
        .iter()
        .find(|o| o.model.id != v.model.id && score_of(o.model).unwrap_or(-1.0) > score_of(v.model).unwrap_or(-1.0));
    match (score_of(v.model), higher) {
        (Some(_), None) => say!(
            "First because ",
            room,
            " and scores highest on Artificial Analysis’s Intelligence Index of the ",
            passing.len().to_string(),
            " that fit for ",
            phrase,
            "."
        ),
        (_, Some(o)) => say!(
            "First because ",
            room,
            ". ",
            o.model.name.0,
            " scores higher but ",
            if o.fit == Fit::Tight {
                "leaves little memory free"
            } else if o.build.is_some_and(|b| b.low_bit) {
                "only fits as a low-quality 2-bit build"
            } else {
                "would be slow on this computer"
            },
            "."
        ),
        (None, None) => say!(
            "First because ",
            room,
            " and suits ",
            phrase,
            ". None of the models that fit has an independent score yet."
        ),
    }
}
