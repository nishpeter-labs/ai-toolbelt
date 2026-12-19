//! Will this model run on this computer, and how fast? Checked in a fixed order: the length of the
//! conversation, then whether the download works on this computer, then memory. Missing evidence stays
//! missing: it's never a guess. All sizes are decimal GB.
use crate::{
    order,
    review::on_hold,
    words::{fixed, grouped},
};
use facts::{Device, FITS, FitBuild, Fits, LocalTask, OPEN_RATES, Preset, RUNS, Run, Runtime, Status};

/// The memory sizes people buy, in GB.
pub const SIZES: [u32; 11] = [8, 16, 24, 32, 48, 64, 96, 128, 192, 256, 512];
/// Conversation lengths, in tokens.
pub const LENGTHS: [u32; 6] = [8192, 32_768, 65_536, 131_072, 262_144, 1_048_576];
/// Agent apps need a long memory: `OpenClaw` recommends 64K or more, and Hermes Agent requires it.
pub const AGENT_LENGTH: u32 = 65536;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fit {
    Verified,
    Estimated,
    Tight,
    Exceeds,
    Setup,
    Unknown,
}
impl Fit {
    pub const fn label(self) -> &'static str {
        match self {
            Fit::Verified => "Verified configuration",
            Fit::Estimated => "Estimated fit",
            Fit::Tight => "Tight fit",
            Fit::Exceeds => "May exceed available memory",
            Fit::Setup => "Needs a different setup",
            Fit::Unknown => "Insufficient evidence",
        }
    }
    pub fn passes(self) -> bool {
        self <= Fit::Tight
    }
}

#[derive(Clone, Copy)]
pub struct Machine {
    pub device: Device,
    pub gb: f64,
    pub reserve: Option<f64>,
    pub preset: Option<&'static Preset>,
}
#[derive(Clone, Copy)]
pub struct Want {
    pub task: LocalTask,
    pub ctx: u32,
    pub runtime: Option<Runtime>,
}

const fn tenths(n: f64) -> f64 {
    ((n * 10.0 + 0.5) as i64) as f64 / 10.0
}
/// "7", "7.5" or "1,024".
pub fn gb(n: f64) -> String {
    if n >= 100.0 {
        grouped((n + 0.5) as u64)
    } else if tenths(n) == (n as i64) as f64 {
        grouped(n as u64)
    } else {
        fixed(n, 1)
    }
}
/// "8K" or "1M".
pub fn length(ctx: u32) -> String {
    match ctx {
        n if n >= 1_048_576 && n % 1_048_576 == 0 => say!((n / 1_048_576).to_string(), "M"),
        n if n >= 1_000_000 => say!(gb(tenths(f64::from(n) / 1e6)), "M"),
        n if n % 1024 == 0 => say!((n / 1024).to_string(), "K"),
        n => grouped(n.into()),
    }
}
fn tokens(ctx: u32) -> String {
    say!(length(ctx), " tokens")
}

impl Machine {
    /// What the system or display keeps unless told otherwise. Our estimate, and visitors can change it.
    pub fn kept(&self) -> f64 {
        if self.device == Device::Gpu {
            1.0
        } else {
            tenths(self.gb * 0.25)
        }
    }
    pub fn usable(&self) -> f64 {
        if let Some(r) = self.reserve {
            return (self.gb - r).max(0.0);
        }
        if let Some(p) = self.preset
            && let Some(u) = p.usable
            && self.gb == p.gb
        {
            return u.gb;
        }
        tenths(self.gb - self.kept())
    }
    pub fn why(&self) -> String {
        let all = say!(gb(self.gb), " GB minus ");
        if let Some(r) = self.reserve {
            return say!(all, "the ", gb(r), " GB you set aside");
        }
        if let Some(p) = self.preset
            && let Some(u) = p.usable
            && self.gb == p.gb
        {
            return u.text.0.into();
        }
        say!(
            all,
            match self.device {
                Device::Gpu => "about 1 GB for the display and driver",
                Device::Mac => "about a quarter that macOS keeps for itself by default",
                _ => "about a quarter for the operating system and apps",
            }
        )
    }
}

/// Why a download got its verdict. The words come later, for the few that are shown.
#[derive(Clone, Copy)]
pub enum Why {
    Hold(&'static str),
    NoApp,
    Needs(&'static str),
    MacOnly,
    Blackwell,
    WrongMachine,
    VllmOnly,
    MlxMac,
    VllmMac,
    NoBuild(Runtime),
    Projector,
    NoSize,
    NoCache,
    TooLong(u32),
    NoDownload,
    Memory,
    Published,
}

#[derive(Clone)]
pub struct Verdict {
    pub model: &'static Fits,
    pub build: Option<&'static FitBuild>,
    pub fit: Fit,
    pub why: Why,
    /// Memory while running, from the least to the most we'd expect.
    pub range: Option<(f64, f64)>,
    pub suits: bool,
    pub run: Option<&'static Run>,
}

/// How one download fares on a computer: the fit, the reason, and the memory it needs (low, high) when known.
type Judgement = (Fit, Why, Option<(f64, f64)>);

fn check(m: &'static Fits, b: &'static FitBuild, pc: &Machine, want: Want, usable: f64) -> Judgement {
    let no = |fit, why| (fit, why, None);
    if let Some(why) = on_hold([say!("build/", b.id.0).as_str()]) {
        return no(Fit::Unknown, Why::Hold(why));
    }
    if b.runtimes.is_empty() {
        return no(Fit::Unknown, Why::NoApp);
    }
    if let Some(needs) = b.needs {
        return no(Fit::Setup, Why::Needs(needs.0));
    }
    if !b.only_on.is_empty() && !b.only_on.contains(&pc.device) {
        return no(
            Fit::Setup,
            if b.only_on[..] == [Device::Mac] {
                Why::MacOnly
            } else if b.nvfp4 {
                Why::Blackwell
            } else {
                Why::WrongMachine
            },
        );
    }
    match want.runtime {
        None if b.runtimes[..] == [Runtime::Vllm] => return no(Fit::Setup, Why::VllmOnly),
        Some(Runtime::Mlx) if pc.device != Device::Mac => return no(Fit::Setup, Why::MlxMac),
        Some(Runtime::Vllm) if pc.device == Device::Mac => return no(Fit::Setup, Why::VllmMac),
        Some(r) if !b.runtimes.contains(&r) => return no(Fit::Setup, Why::NoBuild(r)),
        _ => {}
    }
    if want.task == LocalTask::Vision && m.needs_projector && !b.includes_projector {
        return no(Fit::Unknown, Why::Projector);
    }
    let Some(size) = b.download_gb else {
        return no(Fit::Unknown, Why::NoSize);
    };
    let (low, high) = match b.vendor_target {
        Some(t) if want.ctx <= t.max_ctx => (size.min(t.gb), t.gb),
        _ => match cache(m, want.ctx) {
            Some(kv) => (size + kv, size + kv + (size * 0.08).max(0.75)),
            None => return no(Fit::Unknown, Why::NoCache),
        },
    };
    let (low, high) = (tenths(low), tenths(high));
    let fit = if high <= usable * 0.9 {
        Fit::Estimated
    } else if high <= usable {
        Fit::Tight
    } else if low <= usable {
        Fit::Exceeds
    } else {
        Fit::Setup
    };
    let short = b.vendor_min.is_some_and(|v| pc.gb < v.gb) && fit == Fit::Estimated;
    (if short { Fit::Tight } else { fit }, Why::Memory, Some((low, high)))
}
/// Memory the conversation itself takes, when it's published.
fn cache(m: &Fits, ctx: u32) -> Option<f64> {
    match m.kv_per8k {
        Some(kv) => Some(kv * f64::from(ctx) / 8192.0),
        None => (ctx <= 8192).then_some(0.0),
    }
}

pub fn judge(m: &'static Fits, pc: &Machine, want: &Want) -> Verdict {
    let suits = m.tasks.contains(&want.task) && (want.task != LocalTask::Vision || m.images);
    let none = |fit, why| Verdict {
        model: m,
        build: None,
        fit,
        why,
        range: None,
        suits,
        run: None,
    };
    if want.ctx > m.ctx {
        return none(Fit::Setup, Why::TooLong(m.ctx));
    }
    if m.builds.is_empty() {
        return none(Fit::Unknown, Why::NoDownload);
    }
    let usable = pc.usable();
    let all: Vec<_> = m
        .builds
        .into_iter()
        .map(|b| (b, check(m, b, pc, *want, usable)))
        .collect();
    // The download we prefer among those that pass, or the closest miss, with a memory reason before any other.
    let first = |test: &dyn Fn(&Judgement) -> bool| all.iter().find(|(_, c)| test(c));
    let best = first(&|c| c.0 == Fit::Estimated)
        .or_else(|| first(&|c| c.0 == Fit::Tight))
        .or_else(|| first(&|c| c.0 == Fit::Exceeds))
        .or_else(|| first(&|c| c.0 == Fit::Setup && c.2.is_some()))
        .or_else(|| first(&|c| c.0 == Fit::Setup))
        .unwrap_or(&all[0]);
    let (b, (fit, why, range)) = (best.0, best.1);
    let run = pc.preset.filter(|_| fit.passes()).and_then(|p| {
        RUNS.iter().find(|r| {
            r.build == b.id
                && usable_run(r)
                && r.hardware == p.id
                && r.status == Status::Community
                && r.ctx.is_some_and(|c| want.ctx <= c)
        })
    });
    Verdict {
        model: m,
        build: Some(b),
        fit: if run.is_some() { Fit::Verified } else { fit },
        why: if run.is_some() { Why::Published } else { why },
        range,
        suits,
        run,
    }
}
pub fn usable_run(r: &Run) -> bool {
    on_hold([
        say!("build/", r.build.0).as_str(),
        say!("run/", r.id.0).as_str(),
        r.src.0,
    ])
    .is_none()
}

/// Every model, best first: how surely it fits, whether it suits the task, whether the download keeps its quality, then
/// the catalogue's order.
/// Among models that fit as well as each other, the one with the higher independent score comes first, so a
/// bigger computer isn't told to start with a model made for phones.
pub fn rank(pc: &Machine, want: &Want) -> Vec<Verdict> {
    let mut all: Vec<Verdict> = FITS.iter().map(|m| judge(m, pc, want)).collect();
    let score = |v: &Verdict| {
        facts::LOCAL_MODELS
            .iter()
            .find(|m| m.id == v.model.id)
            .and_then(|m| m.aa)
            .map_or(-1.0, |a| a.score)
    };
    let key = |v: &Verdict| (v.fit, !v.suits, v.build.is_some_and(|b| b.low_bit));
    order(&mut all, |a, b| {
        key(a) < key(b) || (key(a) == key(b) && score(a) > score(b))
    });
    all
}
/// The model's Intelligence Index, when it has one.
pub fn score_of(m: &Fits) -> Option<f64> {
    facts::LOCAL_MODELS
        .iter()
        .find(|x| x.id == m.id)
        .and_then(|x| x.aa)
        .map(|a| a.score)
}

/// The next memory size that would add models for this task, and which ones.
pub fn unlock(pc: &Machine, want: &Want) -> Option<(u32, Vec<&'static Fits>)> {
    let good = |v: &Verdict| v.fit.passes() && v.suits && !v.build.is_some_and(|b| b.low_bit);
    let now: Vec<_> = rank(pc, want).into_iter().filter(good).map(|v| v.model.id).collect();
    SIZES.into_iter().filter(|s| f64::from(*s) > pc.gb).find_map(|s| {
        let more: Vec<_> = rank(
            &Machine {
                device: pc.device,
                gb: s.into(),
                reserve: None,
                preset: None,
            },
            want,
        )
        .into_iter()
        .filter(good)
        .map(|v| v.model)
        .filter(|m| !now.contains(&m.id))
        .collect();
        (!more.is_empty()).then_some((s, more))
    })
}

impl Verdict {
    /// One plain sentence for the verdict.
    pub fn reason(&self, pc: &Machine, want: &Want) -> String {
        let usable = gb(pc.usable());
        match self.why {
            Why::Hold(why) => why.into(),
            Why::NoApp => "Which apps can run this build hasn’t been confirmed yet.".into(),
            Why::Needs(what) => say!("This build needs ", what, "."),
            Why::MacOnly => "This build runs on Apple silicon Macs only.".into(),
            Why::Blackwell => "This build needs an NVIDIA Blackwell GPU with vLLM.".into(),
            Why::WrongMachine => "This build doesn’t run on this kind of computer.".into(),
            Why::VllmOnly => {
                "This build is for vLLM on an NVIDIA Blackwell GPU. Choose vLLM under More options.".into()
            }
            Why::MlxMac => "MLX runs on Apple silicon Macs only.".into(),
            Why::VllmMac => "vLLM doesn’t run on Macs.".into(),
            Why::NoBuild(r) => say!(
                "There’s no ",
                runtime_name(r),
                " build of this model in our catalog yet."
            ),
            Why::Projector => {
                "Image input needs a vision projector, and its size isn’t published for this build.".into()
            }
            Why::NoSize => "The size of this build isn’t known yet.".into(),
            Why::NoCache => say!(
                "The model’s memory use per token (KV cache) isn’t published, so ",
                tokens(want.ctx),
                " can’t be estimated. Try 8K."
            ),
            Why::TooLong(most) => say!(
                "This model supports up to ",
                tokens(most),
                "; you asked for ",
                tokens(want.ctx),
                "."
            ),
            Why::NoDownload => "No downloadable build is traced in our catalog yet.".into(),
            Why::Published => say!(
                "A published run used this exact build on the ",
                pc.preset.map_or("", |p| p.name.0),
                ", at up to ",
                tokens(self.run.and_then(|r| r.ctx).unwrap_or(0)),
                "."
            ),
            Why::Memory => {
                let (low, high) = self.range.unwrap_or((0.0, 0.0));
                let (low, high) = (gb(low), gb(high));
                let minimum = self.build.and_then(|b| b.vendor_min).filter(|v| pc.gb < v.gb);
                match self.fit {
                    Fit::Tight if minimum.is_none() => say!(
                        "Needs up to about ",
                        high,
                        " GB of your ",
                        usable,
                        " GB usable, so close other apps."
                    ),
                    Fit::Exceeds => say!(
                        "Needs about ",
                        low,
                        "–",
                        high,
                        " GB; the top of that range is more than your ",
                        usable,
                        " GB usable."
                    ),
                    Fit::Setup => say!(
                        "Needs about ",
                        low,
                        " GB or more; you have about ",
                        usable,
                        " GB usable."
                    ),
                    _ => say!(
                        "Needs about ",
                        low,
                        "–",
                        high,
                        " GB; you have about ",
                        usable,
                        " GB usable.",
                        minimum.map_or(String::new(), |v| say!(" ", v.text.0, "."))
                    ),
                }
            }
        }
    }
    /// What the memory estimate is made of.
    pub fn assumptions(&self, want: &Want) -> Vec<String> {
        let Some(b) = self.build.filter(|_| self.range.is_some()) else {
            return vec![];
        };
        if let Some(t) = b.vendor_target
            && want.ctx <= t.max_ctx
        {
            return vec![say!(t.text.0, ".")];
        }
        vec![
            say!(
                "Weights: about ",
                gb(b.download_gb.unwrap_or(0.0)),
                " GB, the size of the download."
            ),
            if self.model.kv_per8k.is_some() {
                say!(
                    "Conversation memory (KV cache) for ",
                    tokens(want.ctx),
                    ": about ",
                    gb(tenths(cache(self.model, want.ctx).unwrap_or(0.0))),
                    " GB, scaled from the report’s 8K figure."
                )
            } else {
                "Conversation memory (KV cache) isn’t published; at a short context it is small.".into()
            },
            "Plus 8% (at least 0.75 GB) for the app’s own working memory.".into(),
        ]
    }
}

pub const fn runtime_name(r: Runtime) -> &'static str {
    match r {
        Runtime::Ollama => "Ollama",
        Runtime::LmStudio => "LM Studio",
        Runtime::LlamaCpp => "llama.cpp",
        Runtime::Mlx => "MLX",
        Runtime::Vllm => "vLLM",
    }
}

/// How fast it would feel. Each new word reads the model's active weights once, so speed follows the
/// computer's memory bandwidth. The ranges were checked against every published run we list.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Pace {
    Slow,
    Comfortable,
    Fast,
}
impl Pace {
    /// People read roughly 5 to 8 tokens a second.
    pub fn of(tps: f64) -> Pace {
        if tps >= 25.0 {
            Pace::Fast
        } else if tps >= 8.0 {
            Pace::Comfortable
        } else {
            Pace::Slow
        }
    }
    pub const fn word(self) -> &'static str {
        match self {
            Pace::Fast => "fast",
            Pace::Comfortable => "comfortable",
            Pace::Slow => "slow",
        }
    }
    pub const fn label(self) -> &'static str {
        match self {
            Pace::Fast => "Fast",
            Pace::Comfortable => "Comfortable",
            Pace::Slow => "Slow",
        }
    }
    pub const fn feels(self) -> &'static str {
        match self {
            Pace::Fast => "quicker than you can read",
            Pace::Comfortable => "about reading speed",
            Pace::Slow => "noticeably slower than reading",
        }
    }
}
pub struct Speed {
    pub low: f64,
    pub high: f64,
    pub per_token: f64,
    pub experts: bool,
}
impl Speed {
    pub fn middle(&self) -> f64 {
        (self.low * self.high).sqrt()
    }
    pub fn words(&self) -> String {
        let round = |n: f64| {
            grouped(if n >= 100.0 {
                (n / 10.0 + 0.5) as u64 * 10
            } else {
                (n + 0.5) as u64
            })
        };
        say!(round(self.low), "–", round(self.high), " tokens/s")
    }
}
pub fn speed(m: &Fits, b: &FitBuild, bandwidth: Option<f64>) -> Option<Speed> {
    let (size, bandwidth) = (b.download_gb?, bandwidth?);
    let (total, active) = (m.total_b.unwrap_or(1.0), m.active_b.unwrap_or(f64::MAX));
    let experts = m.total_b.is_some() && active < total * 0.9;
    let per_token = if experts { size * active / total } else { size };
    let (a, z) = if experts { (0.22, 0.5) } else { (0.5, 0.8) };
    (per_token > 0.0).then(|| Speed {
        low: bandwidth * a / per_token,
        high: bandwidth * z / per_token,
        per_token,
        experts,
    })
}

/// The same model's cloud price, or the one closest in size.
pub fn cloud_twin(m: &Fits) -> &'static str {
    if let Some(r) = OPEN_RATES.iter().find(|r| r.model == m.id) {
        return r.id.0;
    }
    let size = |id: &str| {
        FITS.iter()
            .find(|x| x.id == id)
            .and_then(|x| x.min_gb)
            .unwrap_or(f64::MAX)
    };
    let here = m.min_gb.unwrap_or(f64::MAX);
    let mut best = &OPEN_RATES[0];
    for r in OPEN_RATES {
        if (size(&r.model) - here).abs() < (size(&best.model) - here).abs() {
            best = r;
        }
    }
    best.id.0
}

/// "from 8 GB, X; from 24 GB, Y": the highest-scoring model a Mac of each size runs well.
pub fn by_size(task: LocalTask) -> Vec<(u32, &'static facts::LocalModel)> {
    let want = Want {
        task: LocalTask::Chat,
        ctx: 8192,
        runtime: None,
    };
    let mut out: Vec<(u32, &facts::LocalModel)> = vec![];
    for s in SIZES {
        let pc = Machine {
            device: Device::Mac,
            gb: s.into(),
            reserve: None,
            preset: None,
        };
        let mut best: Option<&facts::LocalModel> = None;
        for (m, f) in facts::LOCAL_MODELS.iter().zip(FITS) {
            let Some(score) = m.aa else { continue };
            let v = judge(f, &pc, &want);
            if m.tasks.contains(&task)
                && v.fit.passes()
                && !v.build.is_some_and(|b| b.low_bit)
                && best.and_then(|b| b.aa).is_none_or(|b| score.score > b.score)
            {
                best = Some(m);
            }
        }
        if let Some(m) = best
            && out.last().is_none_or(|(_, last)| last.id != m.id)
        {
            out.push((s, m));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::holding;
    use facts::{FITS, PRESETS};

    #[test]
    fn a_withdrawn_speed_keeps_the_fit_and_a_doubted_size_stops_it() {
        let run = RUNS
            .iter()
            .find(|r| r.status == Status::Community)
            .expect("a community speed run");
        let model = FITS
            .iter()
            .find(|m| m.builds.iter().any(|b| b.id == run.build))
            .unwrap();
        let preset = PRESETS.iter().find(|p| p.id == run.hardware).unwrap();
        let pc = Machine {
            device: preset.device,
            gb: preset.gb,
            reserve: None,
            preset: Some(preset),
        };
        let want = Want {
            task: LocalTask::Chat,
            ctx: run.ctx.unwrap_or(4096),
            runtime: None,
        };
        let base = judge(model, &pc, &want);
        assert!(usable_run(run));
        let speed = format!("run/{}", run.id).leak();
        let size = format!("build/{}", run.build).leak();
        holding(&[(speed, "Speed withdrawn")], || {
            assert!(!usable_run(run), "a withdrawn speed isn't quoted");
            let v = judge(model, &pc, &want);
            assert!(
                v.run.is_none() && v.range == base.range && (v.fit == base.fit || base.fit == Fit::Verified),
                "the fit stays"
            );
        });
        holding(&[(size, "Checking the download size")], || {
            let v = judge(model, &pc, &want);
            assert!(
                v.build.is_none_or(|b| b.id != run.build) || (v.fit == Fit::Unknown && v.range.is_none()),
                "a doubted download isn't recommended"
            );
        });
    }
}
