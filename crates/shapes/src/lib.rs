//! What each fact in `data/` looks like.
//!
//! The same types are used twice. While building, the `load` feature reads them from JSON and refuses a
//! field it doesn't know. The finished site has them as plain constants, so nothing is parsed or checked
//! in a visitor's browser.
use std::fmt;
use std::ops::Deref;

pub mod day;
pub use day::Day;

/// Text that lives as long as the program.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Text(pub &'static str);
impl Deref for Text {
    type Target = str;
    fn deref(&self) -> &str {
        self.0
    }
}
impl fmt::Display for Text {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.0)
    }
}
impl AsRef<str> for Text {
    fn as_ref(&self) -> &str {
        self.0
    }
}
impl PartialEq<str> for Text {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}
impl PartialEq<&str> for Text {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

/// A fixed list that lives as long as the program.
#[derive(Clone, Copy, PartialEq)]
pub struct List<T: 'static>(pub &'static [T]);
impl<T> Default for List<T> {
    fn default() -> Self {
        List(&[])
    }
}
impl<T> Deref for List<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        self.0
    }
}
impl<T> IntoIterator for List<T> {
    type Item = &'static T;
    type IntoIter = std::slice::Iter<'static, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

// Printing a fact with {:?} gives the Rust that recreates it. That is how `facts` compiles data/ in.
impl fmt::Debug for Text {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Text({:?})", self.0)
    }
}
impl<T: fmt::Debug> fmt::Debug for List<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "List(&{:?})", self.0)
    }
}

#[cfg(feature = "load")]
mod load {
    use super::{List, Text};
    use serde::{Deserialize, Deserializer};
    impl<'de> Deserialize<'de> for Text {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            Ok(Text(String::deserialize(d)?.leak()))
        }
    }
    /// A JSON object as a list of pairs, in the file's order.
    pub fn pairs<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<List<(Text, T)>, D::Error> {
        struct Pairs<T>(std::marker::PhantomData<T>);
        impl<'de, T: Deserialize<'de>> serde::de::Visitor<'de> for Pairs<T> {
            type Value = Vec<(Text, T)>;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("names and values")
            }
            fn visit_map<M: serde::de::MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
                let mut out = vec![];
                while let Some(pair) = map.next_entry()? {
                    out.push(pair);
                }
                Ok(out)
            }
        }
        Ok(List(d.deserialize_map(Pairs(std::marker::PhantomData))?.leak()))
    }
    impl<'de, T: Deserialize<'de>> Deserialize<'de> for List<T> {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            Ok(List(Vec::deserialize(d)?.leak()))
        }
    }
}

/// A fixed set of words, such as a kind of computer.
macro_rules! words {
    ($($(#[$about:meta])* $name:ident { $($item:ident = $word:literal),* $(,)? })*) => { $(
        $(#[$about])*
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[cfg_attr(feature = "load", derive(serde::Deserialize))]
        pub enum $name { $(#[cfg_attr(feature = "load", serde(rename = $word))] $item),* }
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$item),*];
            pub const fn word(self) -> &'static str { match self { $($name::$item => $word),* } }
            pub fn from_word(word: &str) -> Option<Self> { Self::ALL.iter().copied().find(|x| x.word() == word) }
        }
        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str(match self { $($name::$item => concat!(stringify!($name), "::", stringify!($item))),* })
            }
        }
    )* };
}

words! {
    /// How much use a plan allows, within its own app. "None" means the maker says it isn't included.
    Band { None = "none", Occasional = "occasional", Regular = "regular", Heavy = "heavy" }
    ModelKind { General = "General", Specialist = "Specialist" }
    Surface { Terminal = "terminal", Editor = "IDE", Both = "both", Cloud = "cloud" }
    /// How a computer holds a model: shared memory on a Mac, a card's own, shared graphics, or plain memory.
    Device { Mac = "mac", Gpu = "gpu", Shared = "shared", Cpu = "cpu" }
    LocalTask {
        Chat = "chat",
        Documents = "documents",
        Coding = "coding",
        Vision = "vision",
        Agents = "agents",
        Automation = "automation",
    }
    Runtime { Ollama = "ollama", LmStudio = "lmstudio", LlamaCpp = "llamacpp", Mlx = "mlx", Vllm = "vllm" }
    Input { Text = "text", Image = "image", Video = "video", Audio = "audio" }
    Size { Small = "small", Desktop = "desktop", Workstation = "workstation", Server = "server" }
    Format { Gguf = "GGUF", Ollama = "Ollama", Mlx = "MLX", Nvfp4 = "NVFP4", Mxfp4 = "MXFP4" }
    /// How well a fact is backed up.
    Status {
        Confirmed = "confirmed",
        Community = "community",
        Vendor = "vendor",
        Snapshot = "snapshot",
        Estimate = "estimate",
        Unresolved = "unresolved",
        Watchlist = "watchlist",
    }
    Pool { Unified = "unified", Vram = "vram", System = "system" }
    MachineKind { System = "system", Gpu = "gpu" }
    OfferKind {
        Store = "store",
        Retailer = "retailer",
        Msrp = "msrp",
        Reported = "reported",
        Converted = "converted",
        None = "none",
    }
    Freshness { Preview = "preview", New = "new" }
    News { Market = "market", Atlas = "atlas", Upcoming = "upcoming" }
    /// What a model needs before it can be picked: a price we list, and an API anyone can use today.
    MustHave { PriceKnown = "priceKnown", PublicAccess = "publicAccess" }
    /// What an app builder's plan hands out: dollars of use, the maker's own credits, tokens or messages.
    Unit { Usd = "usd", Credits = "credits", Tokens = "tokens", Messages = "messages" }
    /// How often a grant arrives. "once" is a welcome amount for a new account.
    Every { Day = "day", Month = "month", Once = "once" }
    /// What a pick names: an API model, a coding tool with the model it runs, an app builder, or a model that makes
    /// images, video or speech.
    Of { Model = "model", ToolModel = "toolModel", Builder = "builder", Media = "media" }
    /// What a media model makes: images, video, speech from text, or text from speech.
    Makes { Images = "images", Video = "video", Voice = "voice", Transcripts = "transcripts" }
    /// Where an agent does its work: on the maker's computers, on one you run, or both.
    Runs { Cloud = "cloud", Yours = "yours", Both = "both" }
}

// ---------- Dates, words and news ----------
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Dates {
    pub updated: Text,
    pub full_review: Text,
    pub score_version: Text,
    pub evidence: Text,
    pub apps: Text,
    pub tools: Text,
    pub plan_limits: Text,
    pub local: Text,
    /// Every day of Local AI research, oldest first. The last is `local`.
    pub local_snapshots: List<Text>,
    pub open_rates: Text,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Job {
    pub id: Text,
    pub name: Text,
    pub why: Text,
    pub evidence_source: List<Text>,
}

/// A tool and a model to start with, when a task needs more than chat. The build writes it from a pick in
/// data/picks.json, so the tool, the model and the reason are said in one place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ToolPick {
    /// An id in data/tools.
    pub tool: Text,
    /// A file name in data/models, which is also its page's address.
    pub model: Text,
    pub name: Text,
    pub why: Text,
    pub also: Option<Text>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Advice {
    pub trial: Text,
    pub limit: Text,
    pub pay: Text,
    pub tip: Text,
    /// A job in data/picks.json whose tool and model to suggest, for a task that needs more than chat.
    pub pick: Option<Text>,
    pub sources: List<Text>,
    pub updated: Text,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Change {
    pub date: Text,
    #[cfg_attr(feature = "load", serde(rename = "type"))]
    pub kind: News,
    pub title: Text,
    pub body: Text,
    pub models: List<Text>,
    pub source: Option<Text>,
}

/// One job in data/picks.json. `models` is its shortlist, in order, and gives it a page. `board` and `pick` name the
/// leaderboard that decides its best model and the model picked from it, for a job that one leaderboard can settle.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Pick {
    pub job: Text,
    pub label: Text,
    #[cfg_attr(feature = "load", serde(default))]
    pub lead: Text,
    #[cfg_attr(feature = "load", serde(default))]
    pub advice: Text,
    #[cfg_attr(feature = "load", serde(default))]
    pub models: List<Text>,
    pub board: Option<Text>,
    #[cfg_attr(feature = "load", serde(default))]
    pub must_have: List<MustHave>,
    /// What `pick` and `runner_up` name. A model when not given.
    pub of: Option<Of>,
    /// File names in data/models, as the boards name them; a tool's id in data/tools and a model's file name
    /// ("claude-code/claude-fable-5-2"); or an id in data/builders, as `of` says.
    pub pick: Option<Text>,
    pub runner_up: Option<Text>,
    pub decided: Option<Text>,
    pub why: Option<Text>,
    /// A line on the runner-up, or on what else is worth knowing.
    pub also: Option<Text>,
    /// The page that shows why, in data/sources/boards.json.
    pub source: Option<Text>,
}

/// One reading of a leaderboard, best first. `npm run boards` writes the scores; only the margin is set by hand.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Board {
    pub board: Text,
    pub name: Text,
    pub read: Text,
    pub source: Text,
    /// How far ahead a model must be to count as better. 20 when not given, which suits Arena-style ratings.
    pub margin: Option<f64>,
    /// For error rates.
    #[cfg_attr(feature = "load", serde(default))]
    pub lower_is_better: bool,
    /// Read by a person from the board's own page, because it publishes no data to read. `npm run boards` leaves it
    /// alone, and `npm run fresh` asks for a new reading each week like any other board.
    #[cfg_attr(feature = "load", serde(default))]
    pub by_hand: bool,
    #[cfg_attr(feature = "load", serde(deserialize_with = "load::pairs"))]
    pub scores: List<(Text, f64)>,
    /// Release days the board itself gives.
    #[cfg_attr(feature = "load", serde(default, deserialize_with = "load::pairs"))]
    pub released: List<(Text, Text)>,
    /// Names as the board writes them: "GPT Image 2.6 Sunburst" for "gpt-image-2-6-sunburst". `npm run boards` writes
    /// them; a board read by hand names the entries the site has no page for, or that pair a tool with a model.
    #[cfg_attr(feature = "load", serde(default, deserialize_with = "load::pairs"))]
    pub labels: List<(Text, Text)>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Shortlist {
    /// The job's name in the page's address.
    pub id: Text,
    pub name: Text,
    pub lead: Text,
    pub advice: Text,
    pub models: List<Text>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Term {
    pub id: Text,
    pub name: Text,
    pub def: Text,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Source {
    pub title: Text,
    pub url: Text,
    pub covers: Text,
}

// ---------- Apps ----------
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Access {
    pub web_search: Option<Band>,
    pub file_uploads: Option<Band>,
    pub image_generation: Option<Band>,
    pub voice: Option<Band>,
    pub deep_research: Option<Band>,
    pub memory: Option<Band>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Allowance {
    pub usage: Band,
    pub limit: Text,
    pub access: Access,
    pub monthly_reports: Option<u32>,
    pub sources: List<Text>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct FreeTier {
    pub includes: List<Text>,
    pub models: List<Text>,
    pub limits: Text,
    pub x: Option<Text>,
    pub sources: List<Text>,
    pub allowance: Allowance,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct PaidTier {
    pub name: Text,
    #[cfg_attr(feature = "load", serde(rename = "monthlyUSD"))]
    pub monthly_usd: f64,
    #[cfg_attr(feature = "load", serde(rename = "yearlyUSD"))]
    pub yearly_usd: Option<f64>,
    pub includes: List<Text>,
    pub models: List<Text>,
    pub note: Option<Text>,
    pub x: Option<Text>,
    pub sources: List<Text>,
    pub allowance: Allowance,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Features {
    pub image_generation: Option<bool>,
    pub voice: Option<bool>,
    pub deep_research: Option<bool>,
    pub file_uploads: Option<bool>,
    pub web_search: Option<bool>,
    pub memory: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Bundle {
    pub name: Text,
    pub summary: Text,
    pub teams: Text,
    pub legacy: Text,
    pub checked: Text,
    pub sources: List<Text>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct App {
    pub id: Text,
    pub name: Text,
    pub lab: Text,
    pub bundle: Option<Bundle>,
    pub free_tier: Option<FreeTier>,
    pub paid_tiers: List<PaidTier>,
    pub features: Features,
    pub feature_note: Option<Text>,
    pub sources: List<Text>,
}

/// The part of an app that picking a plan needs. `facts` works it out, so a page that only picks plans
/// doesn't carry every plan's full description.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Plans {
    pub id: Text,
    pub name: Text,
    pub plans: List<Plan>,
    pub bundle: Option<Text>,
    pub features: Features,
    pub feature_note: Option<Text>,
    pub free_note: Option<Text>,
    pub source: Option<Source>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Plan {
    pub name: Text,
    pub price: f64,
    pub allowance: Allowance,
}

// ---------- Coding tools ----------
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct ToolPlan {
    pub name: Text,
    #[cfg_attr(feature = "load", serde(rename = "monthlyUSD"))]
    pub monthly_usd: Option<f64>,
    #[cfg_attr(feature = "load", serde(rename = "yearlyUSD"))]
    pub yearly_usd: Option<f64>,
    pub note: Option<Text>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Tool {
    pub id: Text,
    pub name: Text,
    pub maker: Text,
    pub surface: Surface,
    pub surfaces: List<Text>,
    pub pricing: List<ToolPlan>,
    pub models: List<Text>,
    pub limits: Text,
    pub status: Option<Text>,
    pub note: Option<Text>,
    pub sources: List<Text>,
}

// ---------- App builders ----------
/// What a plan gives, such as 100 credits a month or $5 once.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Grant {
    pub amount: f64,
    pub unit: Unit,
    pub every: Every,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct BuilderPlan {
    pub name: Text,
    #[cfg_attr(feature = "load", serde(rename = "monthlyUSD"))]
    pub monthly_usd: f64,
    /// The monthly price when paid for a year, where the maker states it.
    #[cfg_attr(feature = "load", serde(rename = "yearlyUSD"))]
    pub yearly_usd: Option<f64>,
    /// The price is for each person on the plan.
    #[cfg_attr(feature = "load", serde(default))]
    pub per_seat: bool,
    pub grants: List<Grant>,
    pub note: Option<Text>,
}

/// A service that builds and hosts an app from a description, for people who don't write the code themselves.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Builder {
    pub id: Text,
    pub name: Text,
    pub maker: Text,
    /// A short mark for its tile, such as "v0", since we don't carry these logos.
    pub mark: Text,
    pub summary: Text,
    /// What the plans include besides building: hosting, a database, a domain, the code.
    pub includes: List<Text>,
    pub plans: List<BuilderPlan>,
    pub note: Option<Text>,
    pub sources: List<Text>,
}

// ---------- Agents ----------
/// A plan an agent comes with, such as Claude Pro at $20 a month. A free plan costs $0.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct AgentPlan {
    pub name: Text,
    #[cfg_attr(feature = "load", serde(rename = "monthlyUSD"))]
    pub monthly_usd: f64,
    pub note: Option<Text>,
}

/// Where an open-source agent's code is published, and under which licence.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Code {
    pub license: Text,
    pub url: Text,
}

/// An AI agent: it does the work, not just the talking, on a computer of its own or one you run.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Agent {
    pub id: Text,
    pub name: Text,
    pub maker: Text,
    /// A short mark for its tile, for makers whose logos we don't carry.
    pub mark: Text,
    pub summary: Text,
    pub runs: Runs,
    /// Where you talk to it: its apps, and chat apps such as Slack.
    pub apps: List<Text>,
    /// The plans it comes with, cheapest first.
    pub plans: List<AgentPlan>,
    /// The app in data/apps whose plans these are, when they are that app's plans.
    pub app: Option<Text>,
    pub code: Option<Code>,
    /// Where it's offered, in the maker's words, or where you can run it.
    pub regions: Text,
    /// When it checks with you before acting.
    pub asks: Text,
    pub good_for: Text,
    pub sources: List<Text>,
}

/// A long guide to one agent: how to start, what it can do, where it runs and what changed in each release.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct AgentGuide {
    /// The agent's id in data/agents.
    pub agent: Text,
    pub lead: Text,
    /// Ways to start, from the simplest.
    pub starts: List<GuideStart>,
    pub abilities: List<GuideAbility>,
    pub places: List<GuidePlace>,
    /// How it keeps you safe, one point each.
    pub safety: List<Text>,
    /// Stable releases, newest first.
    pub releases: List<GuideRelease>,
    pub sources: List<Text>,
}

/// One way to start, for one kind of person.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct GuideStart {
    pub who: Text,
    pub title: Text,
    pub text: Text,
    /// Commands to type, in order, each with what it is for.
    #[cfg_attr(feature = "load", serde(default))]
    pub commands: List<GuideCommand>,
    /// A button to the maker's page for this way in.
    pub link: Option<GuideLink>,
    pub source: Text,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct GuideLink {
    pub label: Text,
    /// The page it opens, by its key in data/sources.
    pub source: Text,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct GuideCommand {
    pub label: Text,
    pub text: Text,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct GuideAbility {
    pub title: Text,
    pub text: Text,
    pub source: Text,
}

/// Somewhere it runs, and what that needs.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct GuidePlace {
    pub name: Text,
    pub needs: Text,
    pub how: Text,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct GuideRelease {
    pub version: Text,
    /// The maker's own name for it, when it has one.
    pub name: Option<Text>,
    /// The release date, as YYYY-MM-DD.
    pub date: Text,
    pub lead: Text,
    pub points: List<Text>,
    pub source: Text,
}

/// A model that makes images, video or speech, or turns speech into text, named as its leaderboard names it.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Media {
    /// Its name on its leaderboard, as a file name: "gpt-image-2-6-sunburst".
    pub id: Text,
    pub name: Text,
    pub maker: Text,
    /// A short mark for its tile, for makers whose logos we don't carry.
    pub mark: Text,
    pub makes: Makes,
    pub summary: Text,
    /// Where you can use it without writing code. Empty when only its API offers it.
    pub apps: List<Text>,
    /// What it costs through its API, in the maker's units, or as a named source gives it.
    pub cost: Text,
    pub sources: List<Text>,
}

// ---------- API models ----------
/// US dollars per 1M tokens, from a date.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Price {
    pub from: Text,
    pub input: f64,
    pub output: f64,
    pub cached: Option<f64>,
    pub batch_out: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct LongPrompt {
    pub over: u32,
    #[cfg_attr(feature = "load", serde(default))]
    pub at_least: bool,
    pub input: f64,
    pub output: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct LongContext {
    pub over: u32,
    pub input_mult: f64,
    pub output_mult: f64,
}

/// An Artificial Analysis result.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Score {
    pub index: f64,
    pub effort: Text,
    pub task_cost: f64,
    pub task_minutes: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Effort {
    pub level: Text,
    pub index: f64,
    pub task_cost: f64,
    pub reasoning_tokens: Option<f64>,
    pub output_tokens: Option<f64>,
    pub task_minutes: Option<f64>,
    pub tps: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Speed {
    pub tps: Option<f64>,
    pub ttfa: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Discounts {
    pub cache_read: Option<f64>,
    pub batch: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Caps {
    pub tools: Option<bool>,
    pub structured: Option<bool>,
    pub computer_use: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct SpeedTier {
    pub name: Text,
    pub mult: f64,
    pub what: Text,
    pub until: Option<Text>,
    pub then: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Model {
    pub id: Text,
    pub name: Text,
    pub lab: Text,
    pub kind: ModelKind,
    pub released: Option<Text>,
    pub verified: Option<Text>,
    pub role: Text,
    pub summary: Text,
    pub caution: Text,
    pub cost: Option<Text>,
    #[cfg_attr(feature = "load", serde(default))]
    pub restricted: bool,
    pub prices: Option<List<Price>>,
    pub tier: Option<LongPrompt>,
    pub long_context: Option<LongContext>,
    pub aa: Option<Score>,
    pub aa_note: Option<Text>,
    pub aa_url: Option<Text>,
    pub context: Option<u32>,
    pub max_input: Option<u32>,
    pub max_output: Option<u32>,
    pub long_decode: bool,
    pub modalities: Text,
    pub access: Text,
    pub tasks: List<Text>,
    pub sources: List<Text>,
    pub price_source: Option<Text>,
    #[cfg_attr(feature = "load", serde(default))]
    pub efforts: List<Effort>,
    pub speed: Option<Speed>,
    pub speed_source: Option<Text>,
    pub discounts: Option<Discounts>,
    pub caps: Option<Caps>,
    #[cfg_attr(feature = "load", serde(default))]
    pub speed_tiers: List<SpeedTier>,
    pub superseded: Option<Text>,
    /// Set when the score is from an older index version: it shows on the model's own page and is never ranked.
    pub score_version: Option<Text>,
    pub retired: Option<Text>,
    pub benchmark_table: Option<Text>,
}

// ---------- Models you run yourself ----------
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Evidence {
    pub src: List<Text>,
    pub status: Status,
    pub note: Option<Text>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct LocalScore {
    pub score: f64,
    pub effort: Option<Text>,
    pub status: Status,
    /// The index version, when it isn't the current one.
    pub version: Option<Text>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Recipe {
    pub text: Text,
    pub src: Text,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Agentic {
    pub automation_bench: f64,
    pub terminal_bench: f64,
    pub terminal_bench_version: Option<Text>,
    pub effort: Option<Text>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct LocalEvidence {
    pub released: Option<Evidence>,
    pub params: Option<Evidence>,
    pub ctx: Option<Evidence>,
    pub license: Option<Evidence>,
    pub aa: Option<Evidence>,
    pub kv: Option<Evidence>,
    pub tools: Option<Evidence>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct VendorTarget {
    pub gb: f64,
    pub max_ctx: u32,
    pub text: Text,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct VendorMin {
    pub gb: f64,
    pub text: Text,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Build {
    pub id: Text,
    pub label: Text,
    pub publisher: Text,
    pub format: Format,
    pub quant: Text,
    pub tag: Option<Text>,
    pub repo: Option<Text>,
    #[cfg_attr(feature = "load", serde(rename = "downloadGB"))]
    pub download_gb: Option<f64>,
    #[cfg_attr(feature = "load", serde(default))]
    pub includes_projector: bool,
    pub runtimes: List<Runtime>,
    #[cfg_attr(feature = "load", serde(default))]
    pub only_on: List<Device>,
    pub ollama_tag: Option<Text>,
    pub vendor_target: Option<VendorTarget>,
    pub vendor_min: Option<VendorMin>,
    pub needs: Option<Text>,
    pub pref: f64,
    pub ev: Evidence,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct LocalModel {
    pub id: Text,
    pub name: Text,
    pub lab: Text,
    #[cfg_attr(feature = "load", serde(rename = "use"))]
    pub good_for: Text,
    pub size: Size,
    #[cfg_attr(feature = "load", serde(rename = "minGB"))]
    pub min_gb: Option<f64>,
    pub released: Option<Text>,
    pub released_basis: Text,
    pub total_b: Option<f64>,
    pub active_b: Option<f64>,
    pub arch: Text,
    pub inputs: List<Input>,
    pub ctx: u32,
    pub ctx_note: Option<Text>,
    pub tasks: List<LocalTask>,
    pub license: Text,
    pub license_url: Option<Text>,
    pub aup_url: Option<Text>,
    pub card: Text,
    pub aa: Option<LocalScore>,
    pub kv_per8k: Option<f64>,
    pub status: Option<Freshness>,
    pub speed_note: Option<Text>,
    pub watch: Option<Text>,
    pub recipe: Option<Recipe>,
    pub agentic: Option<Agentic>,
    pub ev: LocalEvidence,
    pub sources: List<Text>,
    pub benchmark_table: Option<Text>,
    pub builds: List<Build>,
}

/// The part of a local model that judging its fit needs, with its downloads in the order we prefer them.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Fits {
    pub id: Text,
    pub name: Text,
    pub lab: Text,
    pub good_for: Text,
    pub min_gb: Option<f64>,
    pub total_b: Option<f64>,
    pub active_b: Option<f64>,
    pub ctx: u32,
    pub tasks: List<LocalTask>,
    pub images: bool,
    pub needs_projector: bool,
    pub kv_per8k: Option<f64>,
    pub builds: List<FitBuild>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct FitBuild {
    pub id: Text,
    pub label: Text,
    pub low_bit: bool,
    pub repo: Option<Text>,
    pub download_gb: Option<f64>,
    pub includes_projector: bool,
    pub nvfp4: bool,
    pub runtimes: List<Runtime>,
    pub only_on: List<Device>,
    pub ollama_tag: Option<Text>,
    pub vendor_target: Option<VendorTarget>,
    pub vendor_min: Option<VendorMin>,
    pub needs: Option<Text>,
    pub sources: List<LocalSource>,
}

/// A computer or card to pick by name. Machines with two separate memories can't be judged by one number, so they're
/// left out.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Preset {
    pub id: Text,
    pub name: Text,
    pub device: Device,
    pub gb: f64,
    pub usable: Option<Usable>,
    pub bandwidth: Option<f64>,
    pub watts: Option<f64>,
}

// ---------- Computers ----------
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Memory {
    pub kind: Pool,
    pub gb: f64,
    pub count: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Usable {
    pub gb: f64,
    pub text: Text,
    pub src: Text,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Watts {
    pub value: f64,
    #[cfg_attr(feature = "load", serde(rename = "type"))]
    pub basis: Text,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Offer {
    pub usd: Option<f64>,
    pub kind: OfferKind,
    pub label: Text,
    pub src: Option<Text>,
    pub checked: Text,
    pub note: Option<Text>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Hardware {
    pub id: Text,
    pub name: Text,
    pub maker: Text,
    pub kind: MachineKind,
    pub category: Text,
    pub device: Device,
    pub pools: List<Memory>,
    #[cfg_attr(feature = "load", serde(rename = "usableGB"))]
    pub usable_gb: Option<Usable>,
    #[cfg_attr(feature = "load", serde(rename = "bandwidthGBs"))]
    pub bandwidth_gbs: Option<f64>,
    pub watts: Option<Watts>,
    pub offer: Offer,
    #[cfg_attr(feature = "load", serde(default))]
    pub split_pools: bool,
    pub note: Option<Text>,
    pub sources: List<Text>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Chip {
    pub id: Text,
    pub name: Text,
    pub gbs: f64,
    pub src: Text,
    pub note: Option<Text>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Run {
    pub id: Text,
    pub build: Text,
    pub hardware: Text,
    pub runtime: Text,
    pub decode_tps: f64,
    pub ctx: Option<u32>,
    pub status: Status,
    pub src: Text,
    pub note: Option<Text>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct LocalSource {
    pub title: Text,
    pub url: Text,
    pub date: Text,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct OpenRate {
    pub id: Text,
    pub model: Text,
    pub name: Text,
    pub input: f64,
    pub output: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Question {
    pub q: Text,
    pub a: Text,
}

/// An app for running models yourself.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct LocalTool {
    pub id: Text,
    pub name: Text,
    pub kind: Text,
    pub platforms: Text,
    pub license: Text,
    pub version: Text,
    pub url: Text,
    pub what: Text,
    pub archived: Option<Text>,
}

// ---------- Published results ----------
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct PageLink {
    pub path: Text,
    pub label: Text,
}

/// One lab's own table of results, as published.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct BenchTable {
    pub id: Text,
    pub model: Text,
    pub lab: Text,
    #[cfg_attr(feature = "load", serde(rename = "release_date"))]
    pub released: Text,
    pub tier: Text,
    #[cfg_attr(feature = "load", serde(rename = "source_url"))]
    pub url: Text,
    #[cfg_attr(feature = "load", serde(rename = "source_type"))]
    pub source_kind: Text,
    pub accessed: Text,
    pub columns: List<Text>,
    pub rows: List<List<Text>>,
    pub notes: Option<Text>,
    pub local_page: Option<PageLink>,
    pub model_page: Option<PageLink>,
    #[cfg_attr(feature = "load", serde(rename = "as_of"))]
    pub as_of: Option<Text>,
    pub verification: Option<Text>,
    #[cfg_attr(feature = "load", serde(rename = "second_source_url"))]
    pub second_url: Option<Text>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Claim {
    pub value: Text,
    pub source: Text,
    #[cfg_attr(feature = "load", serde(rename = "source_ids_found", default))]
    pub found_in: List<Text>,
}

/// Two published numbers for the same thing that don't agree.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Conflict {
    pub benchmark: Text,
    pub model: Text,
    pub values: List<Claim>,
    #[cfg_attr(feature = "load", serde(rename = "likely_cause"))]
    pub cause: Text,
    #[cfg_attr(feature = "load", serde(rename = "source_ids_found", default))]
    pub found_in: List<Text>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "load", derive(serde::Deserialize), serde(rename_all = "camelCase", deny_unknown_fields))]
pub struct Reading {
    pub area: Text,
    pub title: Text,
    pub url: Text,
    #[cfg_attr(feature = "load", serde(rename = "type"))]
    pub kind: Text,
    pub checked: Text,
}
