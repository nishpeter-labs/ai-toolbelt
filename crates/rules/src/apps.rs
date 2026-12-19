//! Which app plan fits: the cheapest plan in each app that covers a task, how often it's used and any
//! features it must have.
use crate::{order, review::on_hold, words::money};
pub use facts::Plan;
use facts::{Access, Allowance, App, Band, PLANS, Plans};

/// Something an app can do.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Feature {
    Search,
    Uploads,
    Images,
    Voice,
    Research,
    Memory,
}
impl Feature {
    pub const ALL: [Feature; 6] = [
        Feature::Search,
        Feature::Uploads,
        Feature::Images,
        Feature::Voice,
        Feature::Research,
        Feature::Memory,
    ];
    /// Its name in addresses.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Search => "webSearch",
            Self::Uploads => "fileUploads",
            Self::Images => "imageGeneration",
            Self::Voice => "voice",
            Self::Research => "deepResearch",
            Self::Memory => "memory",
        }
    }
    pub const fn label(self) -> &'static str {
        match self {
            Self::Search => "Web search",
            Self::Uploads => "File uploads",
            Self::Images => "Makes images",
            Self::Voice => "Voice chat",
            Self::Research => "Deep research",
            Self::Memory => "Memory",
        }
    }
    pub const fn short(self) -> &'static str {
        match self {
            Self::Search => "Search",
            Self::Uploads => "Uploads",
            Self::Images => "Images",
            Self::Voice => "Voice",
            Self::Research => "Research",
            Self::Memory => "Memory",
        }
    }
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.key() == key)
    }
    pub fn access(self, a: &Access) -> Option<Band> {
        match self {
            Self::Search => a.web_search,
            Self::Uploads => a.file_uploads,
            Self::Images => a.image_generation,
            Self::Voice => a.voice,
            Self::Research => a.deep_research,
            Self::Memory => a.memory,
        }
    }
}

/// An everyday task, in the order the site lists them.
#[derive(PartialEq)]
pub struct Task {
    pub id: &'static str,
    pub short: &'static str,
    pub phrase: &'static str,
    pub needs: &'static [Feature],
}
pub static TASKS: [Task; 8] = [
    Task {
        id: "writing",
        short: "Writing",
        phrase: "Writing and editing",
        needs: &[],
    },
    Task {
        id: "learning",
        short: "Studying",
        phrase: "Learning and studying",
        needs: &[Feature::Uploads],
    },
    Task {
        id: "search",
        short: "Research",
        phrase: "Looking things up",
        needs: &[Feature::Search],
    },
    Task {
        id: "coding",
        short: "Coding",
        phrase: "Coding basics",
        needs: &[],
    },
    Task {
        id: "images",
        short: "Images",
        phrase: "Making images and media",
        needs: &[Feature::Images],
    },
    Task {
        id: "work",
        short: "Work docs",
        phrase: "Work documents and data",
        needs: &[Feature::Uploads],
    },
    Task {
        id: "planning",
        short: "Planning",
        phrase: "Planning and everyday tasks",
        needs: &[],
    },
    Task {
        id: "advice",
        short: "Advice",
        phrase: "Practical advice and how-to",
        needs: &[],
    },
];
pub fn task(id: &str) -> Option<&'static Task> {
    TASKS.iter().find(|t| t.id == id)
}

/// How often, from least to most.
pub const USAGE: [Band; 3] = [Band::Occasional, Band::Regular, Band::Heavy];

/// What a visitor asked for.
#[derive(Clone, PartialEq)]
pub struct Need {
    pub task: &'static Task,
    pub extra: Vec<Feature>,
    pub usage: Band,
    pub reports: Option<u32>,
}
impl Need {
    pub fn new(task: &'static Task, usage: Band) -> Self {
        Need {
            task,
            extra: vec![],
            usage,
            reports: None,
        }
    }
    /// The task's own features first, then the extra ones.
    pub fn required(&self) -> Vec<Feature> {
        let mut all = self.task.needs.to_vec();
        for f in &self.extra {
            if !all.contains(f) {
                all.push(*f);
            }
        }
        all
    }
}

/// Why a plan doesn't fit.
#[derive(Clone, PartialEq)]
pub enum Miss {
    Hold(&'static str),
    Unavailable(Feature),
    Unverified(Feature),
    QuotaUnknown,
    Quota(u32),
    TooLittle,
}
impl Miss {
    pub fn say(&self) -> String {
        match self {
            Miss::Hold(why) => (*why).into(),
            Miss::Unavailable(f) => [f.label(), "unavailable"].join(" "),
            Miss::Unverified(f) => [f.label(), "unverified"].join(" "),
            Miss::QuotaUnknown => "Monthly research quota unknown".into(),
            Miss::Quota(n) => crate::say!("Limited to ", crate::words::grouped((*n).into()), " reports per month"),
            Miss::TooLittle => "Below requested usage".into(),
        }
    }
}

/// Whether an allowance covers these features at this level of use.
pub fn covers(a: &Allowance, required: &[Feature], usage: Band, reports: Option<u32>) -> bool {
    if let Some(n) = reports
        && required.contains(&Feature::Research)
        && a.monthly_reports.unwrap_or(0) < n
    {
        return false;
    }
    let enough = |band: Option<Band>| band.is_some_and(|b| b != Band::None && b >= usage);
    if required.is_empty() {
        enough(Some(a.usage))
    } else {
        required.iter().all(|f| enough(f.access(&a.access)))
    }
}

fn miss(app: &Plans, plan: &Plan, need: &Need, required: &[Feature]) -> Option<Miss> {
    let a = &plan.allowance;
    let missing = required.iter().find(|f| f.access(&a.access) == Some(Band::None));
    let unknown = required.iter().find(|f| f.access(&a.access).is_none());
    let key = say!("plan/", app.id.0, "/", plan.name.0);
    if let Some(why) = on_hold(std::iter::once(key.as_str()).chain(a.sources.into_iter().map(|s| s.0))) {
        return Some(Miss::Hold(why));
    }
    if let Some(f) = missing {
        return Some(Miss::Unavailable(*f));
    }
    if let Some(f) = unknown {
        return Some(Miss::Unverified(*f));
    }
    // A research quota in doubt matters only to someone who asked for a number of reports.
    if need.reports.is_some()
        && required.contains(&Feature::Research)
        && let Some(why) = on_hold([say!("reports/", app.id.0, "/", plan.name.0).as_str()])
    {
        return Some(Miss::Hold(why));
    }
    match (need.reports, a.monthly_reports) {
        (Some(_), None) => return Some(Miss::QuotaUnknown),
        (Some(wanted), Some(quota)) if wanted > quota => return Some(Miss::Quota(quota)),
        _ => {}
    }
    (!covers(a, required, need.usage, need.reports)).then_some(Miss::TooLittle)
}

/// An app's best plan for a need.
#[derive(Clone)]
pub struct Row {
    pub app: &'static Plans,
    pub plan: &'static Plan,
    pub miss: Option<Miss>,
    pub over: bool,
    /// The next plan up that allows more of what's needed.
    pub upgrade: Option<&'static Plan>,
    /// The plan below, and why it wasn't enough.
    pub cheaper: Option<(&'static Plan, Option<Miss>)>,
    pub hold: Option<&'static str>,
}
pub struct Picks {
    pub required: Vec<Feature>,
    pub fit: Vec<Row>,
    pub close: Vec<Row>,
}

pub const ANY_BUDGET: f64 = 1e9;

pub fn pick(need: &Need, budget: f64) -> Picks {
    pick_from(PLANS, need, budget)
}

/// The same, from a given list of apps.
pub fn pick_from(apps: &'static [Plans], need: &Need, budget: f64) -> Picks {
    let required = need.required();
    let mut rows: Vec<Row> = apps
        .iter()
        .filter_map(|app| {
            let mut tiers: Vec<(&'static Plan, Option<Miss>)> = app
                .plans
                .into_iter()
                .map(|p| (p, miss(app, p, need, &required)))
                .collect();
            order(&mut tiers, |a, b| a.0.price < b.0.price);
            let quota = |m: &Option<Miss>| matches!(m, Some(Miss::QuotaUnknown));
            let at = tiers
                .iter()
                .position(|t| t.1.is_none())
                .or_else(|| tiers.iter().position(|t| quota(&t.1)))
                .unwrap_or(0);
            let (plan, why) = tiers.get(at)?.clone();
            let more = |p: &Plan| {
                if required.is_empty() {
                    p.allowance.usage > plan.allowance.usage
                } else {
                    required
                        .iter()
                        .any(|f| f.access(&p.allowance.access) != f.access(&plan.allowance.access))
                }
            };
            let hold = tiers
                .iter()
                .filter(|t| t.0.price <= plan.price)
                .find_map(|t| match t.1 {
                    Some(Miss::Hold(why)) => Some(why),
                    _ => None,
                });
            Some(Row {
                app,
                over: plan.price > budget,
                miss: why,
                hold,
                upgrade: tiers
                    .iter()
                    .find(|t| t.1.is_none() && t.0.price > plan.price && more(t.0))
                    .map(|t| t.0),
                cheaper: tiers.iter().rev().find(|t| t.0.price < plan.price).cloned(),
                plan,
            })
        })
        .collect();
    order(&mut rows, |a, b| a.plan.price < b.plan.price);
    let (fit, close) = rows
        .into_iter()
        .partition(|r| !r.over && r.miss.is_none() && r.hold.is_none());
    Picks { required, fit, close }
}

/// The app to start with, or the ones that tie.
pub struct Start {
    pub first: Vec<Row>,
    pub why: String,
}

fn allowance(row: &Row, required: &[Feature]) -> Band {
    let a = &row.plan.allowance;
    required
        .iter()
        .map(|f| f.access(&a.access).unwrap_or(Band::None))
        .min()
        .unwrap_or(a.usage)
}
/// How many of the six features a plan covers for certain.
pub fn features(a: &Allowance) -> usize {
    Feature::ALL
        .iter()
        .filter(|f| f.access(&a.access).is_some_and(|b| b != Band::None))
        .count()
}

impl Picks {
    /// The plans at the lowest price that fits.
    pub fn cheapest(&self) -> impl Iterator<Item = &Row> {
        let price = self.fit.first().map(|r| r.plan.price);
        self.fit.iter().filter(move |r| Some(r.plan.price) == price)
    }
    /// The one app to start with: the lowest price, then the most generous allowance we've verified for this
    /// task, then the most verified features. None while a plan that could change it is on hold, or when the
    /// rule can't separate two apps.
    pub fn start(&self) -> Option<Start> {
        if self.fit.is_empty() || self.close.iter().any(|r| r.hold.is_some()) {
            return None;
        }
        let mut tied: Vec<&Row> = self.cheapest().collect();
        let rank = |r: &Row| (allowance(r, &self.required), features(&r.plan.allowance));
        order(&mut tied, |a, b| rank(a) > rank(b));
        let best = tied[0];
        let name = best.app.name.0;
        let plans = say!(
            tied.len().to_string(),
            if best.plan.price == 0.0 { " free" } else { "" },
            " plans that fit"
        );
        let why = match tied.get(1).map(|r| rank(r)) {
            None => say!(name, " has the lowest price that covers what you need."),
            Some(next) if next == rank(best) => return None,
            Some(next) if next.0 < rank(best).0 => say!(name, " has the most generous allowance of the ", plans, "."),
            Some(_) => say!(
                "The ",
                plans,
                " offer about the same allowance. ",
                name,
                "’s covers the most other features."
            ),
        };
        Some(Start {
            first: vec![best.clone()],
            why,
        })
    }
    /// The apps to start with. Those with the same price and the same allowance are equals.
    pub fn equals(&self) -> Option<Start> {
        if self.fit.is_empty() || self.close.iter().any(|r| r.hold.is_some()) {
            return None;
        }
        let best = self.cheapest().map(|r| allowance(r, &self.required)).max()?;
        let mut first: Vec<Row> = self
            .cheapest()
            .filter(|r| allowance(r, &self.required) == best)
            .cloned()
            .collect();
        order(&mut first, |a, b| {
            features(&a.plan.allowance) > features(&b.plan.allowance)
        });
        let (all, price) = (self.cheapest().count(), first[0].plan.price);
        let name = first[0].app.name.0;
        let why = match (first.len(), all) {
            (1, 1) => say!(name, " is the cheapest plan that covers this."),
            (1, n) => say!(
                name,
                " allows the most of the ",
                n.to_string(),
                if price == 0.0 { " free" } else { "" },
                " plans that fit."
            ),
            (n, _) => say!(
                n.to_string(),
                if price == 0.0 {
                    " free plans allow"
                } else {
                    " plans cost the same and allow"
                },
                " about as much as each other. Try the one you like best."
            ),
        };
        Some(Start { first, why })
    }
}

/// "Free, then $8 to $500"
pub fn price_range(app: &App) -> String {
    let (low, high) = app.paid_tiers.0.iter().fold((f64::MAX, 0f64), |(l, h), t| {
        (l.min(t.monthly_usd), h.max(t.monthly_usd))
    });
    say!(
        if app.free_tier.is_some() { "Free, then " } else { "" },
        money(low),
        " to ",
        money(high)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::holding;
    fn first(id: &str, usage: Band, budget: f64) -> Option<String> {
        pick(&Need::new(task(id).unwrap(), usage), budget).start().map(|s| {
            format!(
                "{} {} {}",
                s.first[0].app.name,
                s.first[0].plan.name,
                money(s.first[0].plan.price)
            )
        })
    }
    fn fits(need: &Need, budget: f64) -> Vec<&'static str> {
        pick(need, budget).fit.iter().map(|r| r.app.id.0).collect()
    }
    fn writing() -> Need {
        Need::new(task("writing").unwrap(), Band::Occasional)
    }

    #[test]
    fn follows_the_published_rule_for_every_task() {
        let chat = ["ChatGPT Free $0"; 3].map(Some);
        let files = [
            Some("ChatGPT Free $0"),
            Some("Gemini Google AI Plus $4.99"),
            Some("Gemini Google AI Ultra (5x) $99.99"),
        ];
        // Heavy image use is a tie: Copilot and Meta AI both cover it for $19.99, so neither is named.
        let expected = [
            ("writing", chat),
            ("coding", chat),
            ("planning", chat),
            ("advice", chat),
            ("learning", files),
            ("work", files),
            ("search", ["Perplexity Free $0"; 3].map(Some)),
            (
                "images",
                [Some("ChatGPT Free $0"), Some("Gemini Google AI Plus $4.99"), None],
            ),
        ];
        let mut ids: Vec<&str> = facts::JOBS.iter().map(|j| j.id.0).collect();
        ids.sort_unstable();
        let mut named: Vec<&str> = expected.iter().map(|e| e.0).collect();
        named.sort_unstable();
        assert_eq!(ids, named, "every task has an expected pick");
        for (id, picks) in expected {
            for (usage, want) in USAGE.into_iter().zip(picks) {
                assert_eq!(first(id, usage, 200.0).as_deref(), want, "{id} {}", usage.word());
            }
        }
    }

    #[test]
    fn never_changes_which_plans_fit_and_says_why() {
        let learning = pick(&Need::new(task("learning").unwrap(), Band::Occasional), 0.0);
        let start = learning.start().unwrap();
        assert!(learning.fit.iter().any(|r| r.app.id == start.first[0].app.id));
        let n = learning.cheapest().count();
        assert_eq!(
            start.why,
            format!(
                "The {n} free plans that fit offer about the same allowance. ChatGPT’s covers the most other features."
            )
        );
        let images = pick(&Need::new(task("images").unwrap(), Band::Regular), 30.0)
            .start()
            .unwrap();
        assert_eq!(images.why, "Gemini has the lowest price that covers what you need.");
    }

    #[test]
    fn is_withheld_while_a_plan_is_under_review_when_nothing_fits_and_on_an_exact_tie() {
        let picked = pick(&writing(), 0.0);
        assert!(picked.start().is_some());
        let mut held = picked.fit[0].clone();
        held.hold = Some("We’re checking a change in the terms.");
        assert!(
            Picks {
                required: vec![],
                fit: picked.fit[1..].to_vec(),
                close: vec![held]
            }
            .start()
            .is_none()
        );
        assert!(
            Picks {
                required: vec![],
                fit: vec![picked.fit[0].clone(), picked.fit[0].clone()],
                close: vec![]
            }
            .start()
            .is_none()
        );
        assert_eq!(first("learning", Band::Heavy, 30.0), None);
    }

    #[test]
    fn a_hold_is_scoped_to_its_plan_and_the_plans_above_it() {
        let before = fits(&writing(), 0.0);
        assert!(before.contains(&"chatgpt"));
        holding(
            &[("plan/chatgpt/Free", "We’re checking a change in the terms.")],
            || {
                assert_eq!(
                    fits(&writing(), 0.0),
                    before.iter().copied().filter(|id| *id != "chatgpt").collect::<Vec<_>>()
                );
                assert!(
                    !fits(&writing(), 100.0).contains(&"chatgpt"),
                    "the paid plans rest on the free one"
                );
            },
        );
        assert_eq!(fits(&writing(), 0.0), before);
    }

    #[test]
    fn an_exact_monthly_quota_budget_and_evidence_determine_the_lowest_match() {
        use facts::{Access, Allowance, Features, List, Plan, Text};
        let allowance = |reports: Option<u32>| Allowance {
            usage: Band::Occasional,
            limit: Text("Shared allowance"),
            monthly_reports: reports,
            sources: List(&[]),
            access: Access {
                deep_research: Some(Band::Occasional),
                web_search: None,
                file_uploads: None,
                image_generation: None,
                voice: None,
                memory: None,
            },
        };
        let app = |published: bool| -> &'static [Plans] {
            let plans: &'static [Plan] = Vec::leak(vec![
                Plan {
                    name: Text("Free"),
                    price: 0.0,
                    allowance: allowance(published.then_some(5)),
                },
                Plan {
                    name: Text("Plus"),
                    price: 20.0,
                    allowance: allowance(published.then_some(25)),
                },
            ]);
            Vec::leak(vec![Plans {
                id: Text("test"),
                name: Text("Test"),
                plans: List(plans),
                bundle: None,
                free_note: None,
                feature_note: None,
                source: None,
                features: Features {
                    image_generation: None,
                    voice: None,
                    deep_research: Some(true),
                    file_uploads: None,
                    web_search: None,
                    memory: None,
                },
            }])
        };
        let need = |count| Need {
            task: task("writing").unwrap(),
            extra: vec![Feature::Research],
            usage: Band::Occasional,
            reports: Some(count),
        };
        let matched = |count, budget, published| pick_from(app(published), &need(count), budget);
        assert_eq!(matched(5, 20.0, true).fit[0].plan.price, 0.0);
        let six = matched(6, 20.0, true);
        assert_eq!(six.fit[0].plan.name, "Plus");
        assert!(
            six.fit[0]
                .cheaper
                .as_ref()
                .and_then(|c| c.1.as_ref())
                .is_some_and(|m| m.say().contains("5 reports per month"))
        );
        assert!(matched(6, 10.0, true).fit.is_empty());
        assert_eq!(matched(6, 10.0, true).close[0].plan.price - 10.0, 10.0);
        assert!(matched(1, 20.0, false).fit.is_empty());
        assert!(
            matched(1, 20.0, false).close[0]
                .miss
                .as_ref()
                .is_some_and(|m| m.say().contains("unknown"))
        );
        assert!(pick(&writing(), 0.0).fit.iter().filter(|r| r.plan.price == 0.0).count() > 1);
    }

    #[test]
    fn a_disputed_research_quota_affects_only_requests_that_count_reports() {
        let research = |reports| Need {
            task: task("writing").unwrap(),
            extra: vec![Feature::Research],
            usage: Band::Occasional,
            reports,
        };
        holding(
            &[("reports/perplexity/Free", "We’re checking the report count.")],
            || {
                assert!(fits(&writing(), 0.0).contains(&"perplexity"));
                assert!(fits(&research(None), 0.0).contains(&"perplexity"));
                let counted = pick(&research(Some(4)), 0.0);
                let row = counted
                    .close
                    .iter()
                    .find(|r| r.app.id == "perplexity")
                    .expect("perplexity is close");
                assert!(row.hold.is_some_and(|h| h.contains("report count")));
            },
        );
    }
}
