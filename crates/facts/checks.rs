//! Checks that span files: dates, references between facts, and text meant for visitors. `build.rs` runs them
//! after reading data/, and a single problem stops the build, so a slip in data/ never reaches the site.
//! Each problem names the file to fix.
use shapes::{
    Advice, Agent, App, Band, BenchTable, Board, Build, Builder, Change, Chip, Dates, Day, Evidence, Hardware, Job,
    LocalModel, LocalSource, LocalTask, LocalTool, Media, Model, ModelKind, News, Of, OfferKind, OpenRate, Pick,
    Question, Reading, Run, Source, Status, Tool,
};
use std::collections::{BTreeMap, BTreeSet};

/// Everything read from data/, for checking.
pub struct All<'a> {
    pub dates: &'a Dates,
    pub apps: &'a [App],
    pub tools: &'a [Tool],
    pub builders: &'a [Builder],
    pub agents: &'a [Agent],
    pub media: &'a [Media],
    pub models: &'a [Model],
    pub local: &'a [LocalModel],
    pub hardware: &'a [Hardware],
    pub jobs: &'a [Job],
    pub advice: &'a BTreeMap<String, Advice>,
    pub picks: &'a [Pick],
    pub boards: &'a [Board],
    pub board_sources: &'a BTreeMap<String, Source>,
    pub changes: &'a [Change],
    pub sources: &'a BTreeMap<String, Source>,
    pub runs: &'a [Run],
    pub questions: &'a [Question],
    pub local_sources: &'a BTreeMap<String, LocalSource>,
    pub research: &'a BTreeMap<String, LocalSource>,
    pub chips: &'a [Chip],
    pub chip_sources: &'a BTreeMap<String, LocalSource>,
    pub open_rates: &'a [OpenRate],
    pub local_tools: &'a [LocalTool],
    pub tables: &'a [BenchTable],
    pub reading: &'a [Reading],
}

fn iso(s: &str) -> bool {
    Day::parse(s).is_some()
}
fn https(s: &str) -> bool {
    s.starts_with("https://")
}
fn slug_id(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}
/// Above zero. Zero, negatives and a missing number (NaN) all fail.
fn positive(v: f64) -> bool {
    v > 0.0
}

fn price_ok(v: f64) -> bool {
    v.is_finite() && v >= 0.0
}
fn gb_ok(v: f64) -> bool {
    v.is_finite() && v > 0.0 && v < 5000.0
}
pub fn slug(name: &str) -> String {
    name.to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// Text written for ourselves that shouldn't reach a visitor. Returns the phrase found.
fn note_to_self(text: &str) -> Option<&'static str> {
    let low = text.to_lowercase();
    let word = |w: &str| text.split(|c: char| !c.is_ascii_alphanumeric()).any(|x| x == w);
    for p in [
        "left blank",
        "price field",
        "before publishing",
        "research snapshot",
        "see source",
    ] {
        if low.contains(p) {
            return Some(p);
        }
    }
    for a in ["on the page", "on that page"] {
        for (at, _) in low.match_indices(a) {
            let rest = low[at + a.len()..].trim_start_matches('s');
            if rest.starts_with(" read") {
                return Some("a page read");
            }
        }
    }
    if word("TODO") {
        return Some("TODO");
    }
    if word("TBC") {
        return Some("TBC");
    }
    None
}

/// Every quoted string in a fact's printed form, which is how its text fields come out.
fn texts(debug: &str) -> Vec<String> {
    let (mut out, mut chars) = (vec![], debug.chars());
    while let Some(c) = chars.next() {
        if c != '"' {
            continue;
        }
        let mut s = String::new();
        while let Some(c) = chars.next() {
            match c {
                '\\' => {
                    if let Some(n) = chars.next() {
                        s.push(n);
                    }
                }
                '"' => break,
                c => s.push(c),
            }
        }
        out.push(s);
    }
    out
}

pub fn check(d: &All) -> Vec<String> {
    let mut p: Vec<String> = vec![];
    let updated = d.dates.updated.0;
    let unique = |p: &mut Vec<String>, what: &str, ids: Vec<&str>| {
        let mut seen = BTreeSet::new();
        for id in ids {
            if !seen.insert(id) {
                p.push(format!("{what}: \"{id}\" is used twice"));
            }
        }
    };
    let known = |k: &str| d.sources.contains_key(k);

    // ---------- Dates ----------
    for (field, v) in [
        ("updated", d.dates.updated),
        ("fullReview", d.dates.full_review),
        ("evidence", d.dates.evidence),
        ("apps", d.dates.apps),
        ("tools", d.dates.tools),
        ("planLimits", d.dates.plan_limits),
        ("local", d.dates.local),
        ("openRates", d.dates.open_rates),
    ] {
        if !iso(v.0) {
            p.push(format!("data/dates.json: \"{field}\" is {v}, not a YYYY-MM-DD date"));
        }
    }
    if d.dates.evidence.0 > updated {
        p.push("data/dates.json: \"evidence\" must be on or before \"updated\"".into());
    }
    let snapshots = d.dates.local_snapshots;
    if snapshots.iter().any(|s| !iso(s)) || !snapshots.windows(2).all(|w| w[0].0 < w[1].0) {
        p.push("data/dates.json: \"localSnapshots\" must be YYYY-MM-DD dates, oldest first, each once".into());
    }
    if snapshots.last() != Some(&d.dates.local) {
        p.push("data/dates.json: the last of \"localSnapshots\" must be \"local\"".into());
    }
    if d.dates.full_review.0 > updated {
        p.push("data/dates.json: \"fullReview\" must be on or before \"updated\"".into());
    }
    // Every page says when the site was last updated, so that date can't fall behind the data.
    let mut newest: Vec<(&str, String)> = d
        .changes
        .iter()
        .filter(|c| c.kind != News::Upcoming)
        .map(|c| (c.date.0, format!("the What's new entry \"{}\"", c.title)))
        .collect();
    newest.extend([
        (d.dates.local.0, "\"local\"".into()),
        (d.dates.apps.0, "\"apps\"".into()),
        (d.dates.tools.0, "\"tools\"".into()),
    ]);
    if let Some((day, what)) = newest.into_iter().max_by(|a, b| a.0.cmp(b.0))
        && day > updated
    {
        p.push(format!(
            "data/dates.json: \"updated\" is {updated}, but {what} is dated {day}"
        ));
    }

    // ---------- Sources ----------
    for (k, s) in d.sources {
        if !https(s.url.0) {
            p.push(format!("data/sources: {k} needs an https address"));
        }
    }

    // ---------- Text meant for visitors ----------
    let mut visitors = |file: String, debug: String| {
        for t in texts(&debug) {
            if let Some(found) = note_to_self(&t) {
                p.push(format!(
                    "{file}: rewrite this for visitors (it says \"{found}\"): \"{}\"",
                    t.chars().take(90).collect::<String>()
                ));
            }
        }
    };
    for m in d.models {
        visitors(format!("data/models/{}.json", slug(&m.name)), format!("{m:?}"));
    }
    for a in d.apps {
        visitors(format!("data/apps/{}.json", a.id), format!("{a:?}"));
    }
    for t in d.tools {
        visitors(format!("data/tools/{}.json", t.id), format!("{t:?}"));
    }
    for b in d.builders {
        visitors(format!("data/builders/{}.json", b.id), format!("{b:?}"));
    }
    for a in d.agents {
        visitors(format!("data/agents/{}.json", a.id), format!("{a:?}"));
    }
    for m in d.media {
        visitors(format!("data/media/{}.json", m.id), format!("{m:?}"));
    }
    for c in d.changes {
        visitors("data/changelog.json".into(), format!("{c:?}"));
    }
    for m in d.local {
        visitors(format!("data/local/models/{}.json", m.id), format!("{m:?}"));
    }
    for r in d.runs {
        visitors("data/local/runs.json".into(), format!("{r:?}"));
    }

    // ---------- API models ----------
    unique(
        &mut p,
        "data/models: model id",
        d.models.iter().map(|m| m.id.0).collect(),
    );
    let ids: BTreeSet<&str> = d.models.iter().map(|m| m.id.0).collect();
    let by_id = |id: &str| d.models.iter().find(|m| m.id == id);
    for m in d.models {
        let who = format!("data/models/{}.json", slug(&m.name));
        if m.sources.is_empty() {
            p.push(format!("{who}: needs at least one source"));
        }
        if let Some(v) = m.verified
            && (!iso(v.0) || v.0 > updated)
        {
            p.push(format!("{who}: \"verified\" must be a date on or before \"updated\""));
        }
        if let Some(next) = m.superseded {
            if next == m.id.0 || !ids.contains(next.0) {
                p.push(format!(
                    "{who}: \"superseded\" names \"{next}\", which isn't another model"
                ));
            } else if let Some(n) = by_id(next.0)
                && n.retired.is_some_and(|r| r.0 <= m.retired.map_or(updated, |x| x.0))
            {
                p.push(format!("{who}: its successor \"{next}\" has already retired"));
            }
        }
        if let Some(r) = m.retired {
            if !iso(r.0) {
                p.push(format!("{who}: \"retired\" must be YYYY-MM-DD"));
            }
            if m.superseded.is_none() {
                p.push(format!(
                    "{who}: a retired model needs \"superseded\", the model that replaces it"
                ));
            }
        }
        if let Some(prices) = m.prices {
            let mut last = "";
            for x in prices {
                if !iso(x.from.0) {
                    p.push(format!("{who}: price date {} isn't YYYY-MM-DD", x.from));
                }
                if x.from.0 < last {
                    p.push(format!("{who}: prices must be in date order"));
                }
                last = x.from.0;
                if !price_ok(x.input) || !price_ok(x.output) {
                    p.push(format!("{who}: input and output prices must be numbers, 0 or more"));
                }
                if x.cached.is_some_and(|v| !price_ok(v)) || x.batch_out.is_some_and(|v| !price_ok(v)) {
                    p.push(format!("{who}: cached and batch prices must be numbers or null"));
                }
            }
            if m.kind == ModelKind::General && !m.price_source.is_some_and(|s| m.sources.contains(&s)) {
                p.push(format!("{who}: \"priceSource\" must be one of its sources"));
            }
        }
        if m.kind == ModelKind::Specialist && m.cost.is_none() {
            p.push(format!("{who}: a specialist model needs \"cost\", one plain sentence"));
        }
        if let Some(aa) = m.aa {
            if !(aa.index > 0.0 && aa.index <= 100.0) {
                p.push(format!("{who}: the Intelligence Index must be between 0 and 100"));
            }
            // "Max · default fallback" is the max setting; "Default" is a model with no settings to choose from.
            let level = aa.effort.to_lowercase();
            let level = level.split(" ·").next().unwrap_or("");
            let headline = m.efforts.iter().find(|e| e.level == level);
            if !m.efforts.is_empty() && !level.is_empty() && level != "default" && headline.is_none() {
                p.push(format!(
                    "{who}: its main score is at {}, which isn't in \"efforts\"",
                    aa.effort
                ));
            }
            if let Some(h) = headline
                && (h.index != aa.index || h.task_cost != aa.task_cost)
            {
                p.push(format!("{who}: the main score and cost differ from \"efforts\""));
            }
            if m.aa_url.is_none() {
                p.push(format!("{who}: a scored model needs \"aaUrl\""));
            }
        }
        if let Some(t) = m.benchmark_table
            && !d.tables.iter().any(|x| x.id == t)
        {
            p.push(format!("{who}: no benchmark table \"{t}\" in data/benchmarks/tables"));
        }
        // The /sources page lists every page a model cites.
        for k in m.sources {
            if let Some(s) = d.sources.get(k.0)
                && !d.reading.iter().any(|r| r.url == s.url)
            {
                p.push(format!(
                    "data/benchmarks/reading-list.json: add {} ({k}), so /sources lists it",
                    s.url
                ));
            }
        }
    }
    let mut slugs: Vec<String> = d
        .models
        .iter()
        .filter(|m| m.kind == ModelKind::General)
        .map(|m| slug(&m.name))
        .collect();
    slugs.sort();
    for w in slugs.windows(2) {
        if w[0] == w[1] {
            p.push(format!("data/models: two models would share the page /models/{}", w[0]));
        }
    }

    // ---------- Apps ----------
    unique(&mut p, "data/apps: app id", d.apps.iter().map(|a| a.id.0).collect());
    for a in d.apps {
        let who = format!("data/apps/{}.json", a.id);
        if a.sources.is_empty() {
            p.push(format!("{who}: needs at least one source"));
        }
        for k in a.sources {
            if !known(k.0) {
                p.push(format!("{who}: cites \"{k}\", which isn't in data/sources"));
            }
        }
        let tiers = a
            .free_tier
            .iter()
            .map(|t| ("Free", 0.0, t.allowance))
            .chain(a.paid_tiers.iter().map(|t| (t.name.0, t.monthly_usd, t.allowance)));
        for (tier, usd, al) in tiers {
            if al.limit.is_empty() {
                p.push(format!("{who}: {tier} needs its allowance described in \"limit\""));
            }
            if let Some(n) = al.monthly_reports
                && (n < 1 || al.access.deep_research.is_none_or(|b| b == Band::None))
            {
                p.push(format!(
                    "{who}: {tier} has a monthly research quota but no deep research"
                ));
            }
            if !price_ok(usd) {
                p.push(format!("{who}: {tier} price must be a number, 0 or more"));
            }
        }
    }

    // ---------- Coding tools ----------
    unique(&mut p, "data/tools: tool id", d.tools.iter().map(|t| t.id.0).collect());
    for t in d.tools {
        if t.sources.is_empty() {
            p.push(format!("data/tools/{}.json: needs at least one source", t.id));
        }
        for k in t.sources {
            if !known(k.0) {
                p.push(format!(
                    "data/tools/{}.json: cites \"{k}\", which isn't in data/sources",
                    t.id
                ));
            }
        }
    }

    // ---------- App builders ----------
    unique(
        &mut p,
        "data/builders: builder id",
        d.builders.iter().map(|b| b.id.0).collect(),
    );
    for b in d.builders {
        p.extend(builder(b, known));
    }

    // ---------- Agents ----------
    unique(
        &mut p,
        "data/agents: agent id",
        d.agents.iter().map(|a| a.id.0).collect(),
    );
    unique(
        &mut p,
        "data/agents: agent name",
        d.agents.iter().map(|a| a.name.0).collect(),
    );
    for a in d.agents {
        p.extend(agent(a, known, d.apps));
    }

    // ---------- Models that make images, video and voice ----------
    unique(&mut p, "data/media: id", d.media.iter().map(|m| m.id.0).collect());
    for m in d.media {
        p.extend(media(m, known));
    }

    // ---------- Picks, What's new and advice ----------
    unique(
        &mut p,
        "data/picks.json: job",
        d.picks.iter().map(|x| x.job.0).collect(),
    );
    let is_model = |name: &str| d.models.iter().any(|m| slug(&m.name) == name);
    for x in d.picks {
        let who = format!("data/picks.json: {}", x.job);
        // A pick by hand, with no board behind it, still says what it is, why, when and where to check.
        let by_hand = x.of.is_some() && x.board.is_none();
        if x.models.is_empty() && x.board.is_none() && !by_hand {
            p.push(format!("{who} needs \"models\", a \"board\", or both"));
        }
        if !x.models.is_empty() && (x.lead.is_empty() || x.advice.is_empty()) {
            p.push(format!("{who} has a page, so it needs a lead and advice"));
        }
        for id in x.models {
            if !ids.contains(id.0) {
                p.push(format!("{who} names \"{id}\", which isn't a model"));
            }
        }
        for name in [x.pick, x.runner_up].into_iter().flatten() {
            let found = match x.of.unwrap_or(Of::Model) {
                Of::Model => is_model(name.0),
                Of::ToolModel => name
                    .0
                    .split_once('/')
                    .is_some_and(|(tool, model)| d.tools.iter().any(|t| t.id == tool) && is_model(model)),
                Of::Builder => d.builders.iter().any(|b| b.id == name),
                Of::Media => d.media.iter().any(|m| m.id == name) || is_model(name.0),
            };
            if !found {
                p.push(format!(
                    "{who} names \"{name}\", which isn't {}",
                    match x.of.unwrap_or(Of::Model) {
                        Of::Model => "in data/models",
                        Of::ToolModel => "a tool in data/tools and a model in data/models, as \"tool/model\"",
                        Of::Builder => "in data/builders",
                        Of::Media => "in data/media or data/models",
                    }
                ));
            }
        }
        if by_hand {
            if x.pick.is_none() || x.why.is_none() || !x.decided.is_some_and(|day| iso(day.0)) {
                p.push(format!(
                    "{who} is picked by hand, so it needs a pick, a why and the day it was decided"
                ));
            }
            if !x
                .source
                .is_some_and(|k| d.board_sources.contains_key(k.0) || known(k.0))
            {
                p.push(format!("{who} needs a \"source\" from data/sources"));
            }
            continue;
        }
        let Some(board) = x.board else { continue };
        if !d.boards.iter().any(|b| b.board == board) {
            p.push(format!("{who} uses the board \"{board}\", which isn't in data/boards"));
        }
        if x.pick.is_none() || x.why.is_none() || !x.decided.is_some_and(|day| iso(day.0)) {
            p.push(format!(
                "{who} has a board, so it needs a pick, a why and the day it was decided"
            ));
        }
        if !x.source.is_some_and(|k| d.board_sources.contains_key(k.0)) {
            p.push(format!("{who} needs a \"source\" from data/sources/boards.json"));
        }
    }
    // Advice that suggests a tool names a pick of a tool and a model.
    for (job, a) in d.advice {
        let Some(pick) = a.pick else { continue };
        if !d
            .picks
            .iter()
            .any(|x| x.job == pick && x.of == Some(Of::ToolModel) && x.pick.is_some())
        {
            p.push(format!(
                "data/advice.json: \"{job}\" suggests \"{pick}\", which isn't a pick of a tool and model in \
                 data/picks.json"
            ));
        }
    }
    for b in d.boards {
        let who = format!("data/boards/{}.json", b.board);
        if !iso(b.read.0) {
            p.push(format!("{who}: \"read\" isn't YYYY-MM-DD"));
        }
        if !d.board_sources.contains_key(b.source.0) {
            p.push(format!(
                "{who} cites \"{}\", which isn't in data/sources/boards.json",
                b.source
            ));
        }
        if b.scores.is_empty() || b.scores.iter().any(|(_, s)| !positive(*s)) {
            p.push(format!("{who}: every score must be above 0"));
        }
        for (name, _) in b.labels {
            if !b.scores.iter().any(|(s, _)| s == name) {
                p.push(format!("{who}: \"labels\" names \"{name}\", which has no score"));
            }
        }
        if b.margin.is_some_and(|m| !positive(m)) {
            p.push(format!("{who}: \"margin\" must be above 0, or left out"));
        }
    }
    for c in d.changes {
        if !iso(c.date.0) {
            p.push(format!(
                "data/changelog.json: \"{}\" has a date that isn't YYYY-MM-DD",
                c.title
            ));
        }
        for id in c.models {
            if !ids.contains(id.0) {
                p.push(format!(
                    "data/changelog.json: \"{}\" names \"{id}\", which isn't a model",
                    c.title
                ));
            }
        }
    }
    for j in d.jobs {
        match d.advice.get(j.id.0) {
            None => p.push(format!("data/advice.json: no advice for \"{}\"", j.id)),
            Some(a) => {
                if a.tip.is_empty() || a.trial.is_empty() || a.limit.is_empty() || a.pay.is_empty() || !iso(a.updated.0)
                {
                    p.push(format!(
                        "data/advice.json: \"{}\" needs a tip, trial, limit, pay and updated date",
                        j.id
                    ));
                }
                if a.sources.is_empty() {
                    p.push(format!("data/advice.json: \"{}\" needs at least one source", j.id));
                }
                for k in a.sources {
                    if !known(k.0) {
                        p.push(format!(
                            "data/advice.json: \"{}\" cites \"{k}\", which isn't in data/sources",
                            j.id
                        ));
                    }
                }
            }
        }
    }

    // ---------- Benchmark tables ----------
    unique(
        &mut p,
        "data/benchmarks/tables: table id",
        d.tables.iter().map(|t| t.id.0).collect(),
    );
    for t in d.tables {
        for row in t.rows {
            if row.len() != t.columns.len() + 1 {
                p.push(format!(
                    "data/benchmarks/tables/{}.json: \"{}\" has {} values for {} columns",
                    t.id,
                    row.first().map_or("", |x| x.0),
                    row.len().saturating_sub(1),
                    t.columns.len()
                ));
            }
        }
    }

    // ---------- Models you run yourself ----------
    let local_known = |k: &str| d.local_sources.contains_key(k);
    for k in d.research.keys() {
        if d.local_sources.contains_key(k) {
            p.push(format!(
                "data/local: source {k} is in both sources.json and research-sources.json"
            ));
        }
    }
    for (k, s) in d.local_sources.iter().chain(d.research) {
        if !https(s.url.0) {
            p.push(format!("data/local: source {k} needs an https address"));
        }
        let ok = match s.date.len() {
            4 => s.date.bytes().all(|c| c.is_ascii_digit()),
            7 => iso(&format!("{}-01", s.date)),
            10 => iso(s.date.0),
            _ => false,
        };
        if !ok {
            p.push(format!(
                "data/local: source {k} needs a date as YYYY, YYYY-MM or YYYY-MM-DD"
            ));
        }
    }
    unique(
        &mut p,
        "data/local/models: model id",
        d.local.iter().map(|m| m.id.0).collect(),
    );
    let local_ids: BTreeSet<&str> = d.local.iter().map(|m| m.id.0).collect();
    let evidence = |p: &mut Vec<String>, who: &str, e: &Evidence| {
        for k in e.src {
            if !local_known(k.0) {
                p.push(format!("{who}: cites \"{k}\", which isn't in data/local/sources.json"));
            }
        }
    };
    let mut builds: Vec<(&LocalModel, &Build)> = vec![];
    for m in d.local {
        let who = format!("data/local/models/{}.json", m.id);
        if !slug_id(m.id.0) {
            p.push(format!("{who}: id must be a lowercase slug"));
        }
        if m.released.is_some_and(|r| !iso(r.0)) {
            p.push(format!("{who}: \"released\" isn't YYYY-MM-DD"));
        }
        if m.ctx == 0 {
            p.push(format!("{who}: context must be a positive number of tokens"));
        }
        if !https(m.card.0) {
            p.push(format!("{who}: the model card needs an https address"));
        }
        if m.sources.is_empty() {
            p.push(format!("{who}: needs at least one source"));
        }
        for k in m.sources {
            if !local_known(k.0) {
                p.push(format!("{who}: cites \"{k}\", which isn't in data/local/sources.json"));
            }
        }
        let ev = m.ev;
        for e in [ev.released, ev.params, ev.ctx, ev.license, ev.aa, ev.kv, ev.tools]
            .into_iter()
            .flatten()
        {
            evidence(&mut p, &who, &e);
        }
        if let Some(aa) = m.aa
            && !(0.0..=100.0).contains(&aa.score)
        {
            p.push(format!("{who}: the Intelligence Index is out of range"));
        }
        if m.kv_per8k.is_some_and(|v| !gb_ok(v)) {
            p.push(format!("{who}: \"kvPer8k\" must be a positive number of GB"));
        }
        // Agents and Automation are only claimed with confirmed tool calling; agents also need a 64K+ context.
        let has = |t: LocalTask| m.tasks.contains(&t);
        if (has(LocalTask::Agents) || has(LocalTask::Automation))
            && ev.tools.is_none_or(|e| e.status != Status::Confirmed)
        {
            p.push(format!(
                "{who}: agents and automation need confirmed tool calling (ev.tools)"
            ));
        }
        if has(LocalTask::Agents) && (!has(LocalTask::Automation) || m.ctx < 65536) {
            p.push(format!("{who}: agents also needs automation and a 64K+ context"));
        }
        if let Some(a) = m.agentic {
            if !(0.0..=100.0).contains(&a.automation_bench) || !(0.0..=100.0).contains(&a.terminal_bench) {
                p.push(format!("{who}: agentic scores must be percentages"));
            }
            if a.terminal_bench_version.is_some_and(|v| v != "4.0" && v != "4.1") {
                p.push(format!("{who}: terminalBenchVersion must be \"4.0\" or \"4.1\""));
            }
        }
        if let Some(t) = m.benchmark_table
            && !d.tables.iter().any(|x| x.id == t)
        {
            p.push(format!("{who}: no benchmark table \"{t}\" in data/benchmarks/tables"));
        }
        // "Smallest build" memory is the smallest download that runs, plus 10%, so it follows the builds.
        let smallest = m
            .builds
            .iter()
            .filter(|b| !b.runtimes.is_empty() && b.needs.is_none())
            .filter_map(|b| b.download_gb)
            .fold(f64::INFINITY, f64::min);
        let expected = smallest.is_finite().then(|| (smallest * 1.1 * 10.0).round() / 10.0);
        if m.min_gb != expected {
            p.push(format!(
                "{who}: \"minGB\" is {:?}, but its builds say {expected:?}",
                m.min_gb
            ));
        }
        for b in m.builds {
            builds.push((m, b));
        }
    }
    unique(
        &mut p,
        "data/local/models: build id",
        builds.iter().map(|(_, b)| b.id.0).collect(),
    );
    for (m, b) in &builds {
        let who = format!("data/local/models/{}.json, build {}", m.id, b.id);
        if !b.id.starts_with(&format!("{}--", m.id)) {
            p.push(format!("{who}: a build id starts with its model's id and \"--\""));
        }
        if b.download_gb.is_some_and(|v| !gb_ok(v)) {
            p.push(format!("{who}: \"downloadGB\" must be a positive number or null"));
        }
        if b.repo.is_some_and(|r| !https(r.0)) {
            p.push(format!("{who}: \"repo\" needs an https address"));
        }
        // File sizes come from the download's own page, so a source from the same publisher must be that page.
        if let Some(repo) = b.repo
            && let Some((folder, _)) = repo.0.rsplit_once('/')
            && folder.starts_with("https://huggingface.co/")
        {
            for k in b.ev.src {
                if let Some(s) = d.local_sources.get(k.0)
                    && s.url.0.starts_with(&format!("{folder}/"))
                    && s.url.0.ends_with("-GGUF")
                    && !s.url.0.eq_ignore_ascii_case(repo.0)
                {
                    p.push(format!(
                        "{who}: cites \"{k}\" ({}), which is another download's page",
                        s.url
                    ));
                }
            }
        }
        evidence(&mut p, &who, &b.ev);
    }
    unique(
        &mut p,
        "data/local/hardware: hardware id",
        d.hardware.iter().map(|h| h.id.0).collect(),
    );
    for h in d.hardware {
        let who = format!("data/local/hardware/{}.json", h.id);
        if !slug_id(h.id.0) {
            p.push(format!("{who}: id must be a lowercase slug (it is the page address)"));
        }
        if h.pools.is_empty() {
            p.push(format!("{who}: needs at least one memory pool"));
        }
        for pool in h.pools {
            if !gb_ok(pool.gb) {
                p.push(format!("{who}: memory must be a positive number of GB"));
            }
        }
        let o = h.offer;
        if o.usd.is_some_and(|v| !positive(v)) {
            p.push(format!("{who}: the price must be a positive US$ amount or null"));
        }
        if o.usd.is_some() && o.kind == OfferKind::None {
            p.push(format!("{who}: a price needs a kind other than \"none\""));
        }
        if !iso(o.checked.0) {
            p.push(format!("{who}: the offer's \"checked\" date isn't YYYY-MM-DD"));
        }
        for k in o
            .src
            .into_iter()
            .chain(h.usable_gb.map(|u| u.src))
            .chain(h.sources.iter().copied())
        {
            if !local_known(k.0) {
                p.push(format!("{who}: cites \"{k}\", which isn't in data/local/sources.json"));
            }
        }
    }
    let build_ids: BTreeSet<&str> = builds.iter().map(|(_, b)| b.id.0).collect();
    for r in d.runs {
        let who = format!("data/local/runs.json: run {}", r.id);
        if !build_ids.contains(r.build.0) {
            p.push(format!("{who}: no build \"{}\"", r.build));
        }
        if !d.hardware.iter().any(|h| h.id == r.hardware) {
            p.push(format!("{who}: no hardware \"{}\"", r.hardware));
        }
        if !positive(r.decode_tps) {
            p.push(format!("{who}: speed must be positive"));
        }
        if !local_known(r.src.0) {
            p.push(format!(
                "{who}: cites \"{}\", which isn't in data/local/sources.json",
                r.src
            ));
        }
    }
    unique(
        &mut p,
        "data/local/tools: tool id",
        d.local_tools.iter().map(|t| t.id.0).collect(),
    );
    unique(
        &mut p,
        "data/local/chips.json: chip id",
        d.chips.iter().map(|c| c.id.0).collect(),
    );
    for c in d.chips {
        if !positive(c.gbs) {
            p.push(format!("data/local/chips.json: {} needs a positive bandwidth", c.id));
        }
        if !d.chip_sources.contains_key(c.src.0) && !local_known(c.src.0) {
            p.push(format!(
                "data/local/chips.json: {} cites \"{}\", which isn't a source",
                c.id, c.src
            ));
        }
    }
    for (k, s) in d.chip_sources {
        if !https(s.url.0) {
            p.push(format!("data/local/chips.json: source {k} needs an https address"));
        }
    }
    for q in d.questions {
        if q.q.trim().is_empty() || q.a.trim().is_empty() {
            p.push("data/local/faq.json: a question or answer is empty".into());
        }
    }
    unique(
        &mut p,
        "data/local/costs.json: cloud rate id",
        d.open_rates.iter().map(|r| r.id.0).collect(),
    );
    for r in d.open_rates {
        if !local_ids.contains(r.model.0) {
            p.push(format!(
                "data/local/costs.json: {} names \"{}\", which isn't a local model",
                r.id, r.model
            ));
        }
        if !(r.input >= 0.0 && r.output > 0.0 && r.output < 100.0) {
            p.push(format!("data/local/costs.json: {} has a price out of range", r.id));
        }
    }
    p
}

/// What's wrong with one app builder: its id, its mark, its sources, and plans that run from cheapest to dearest,
/// each paid one saying what it gives.
fn builder(b: &Builder, known: impl Fn(&str) -> bool) -> Vec<String> {
    let who = format!("data/builders/{}.json", b.id);
    let mut p = vec![];
    if !slug_id(b.id.0) {
        p.push(format!("{who}: the id must be lowercase letters, digits and dashes"));
    }
    if b.mark.is_empty() || b.mark.chars().count() > 3 {
        p.push(format!("{who}: the mark must be 1 to 3 characters"));
    }
    if b.sources.is_empty() {
        p.push(format!("{who}: needs at least one source"));
    }
    for k in b.sources {
        if !known(k.0) {
            p.push(format!("{who}: cites \"{k}\", which isn't in data/sources"));
        }
    }
    if b.plans.is_empty() {
        p.push(format!("{who}: needs at least one plan"));
    }
    if b.plans.windows(2).any(|w| w[0].monthly_usd > w[1].monthly_usd) {
        p.push(format!("{who}: list the plans from cheapest to dearest"));
    }
    for plan in b.plans {
        let tier = plan.name;
        if !price_ok(plan.monthly_usd) {
            p.push(format!("{who}: {tier} price must be a number, 0 or more"));
        }
        if plan.yearly_usd.is_some_and(|y| !price_ok(y) || y > plan.monthly_usd) {
            p.push(format!(
                "{who}: {tier} yearly price is the monthly price when paid for a year, so it can't be more"
            ));
        }
        if plan.monthly_usd > 0.0 && plan.grants.is_empty() {
            p.push(format!(
                "{who}: {tier} is paid, so it needs what it gives under \"grants\""
            ));
        }
        for g in plan.grants {
            if !(g.amount.is_finite() && positive(g.amount)) {
                p.push(format!("{who}: {tier} gives an amount that must be above 0"));
            }
        }
    }
    p
}

/// What's wrong with one agent: its id, mark and sources, plans from cheapest to dearest that match the app it
/// names, and open code with a licence and a link.
fn media(m: &Media, known: impl Fn(&str) -> bool) -> Vec<String> {
    let who = format!("data/media/{}.json", m.id);
    let mut p = vec![];
    if !slug_id(m.id.0) {
        p.push(format!(
            "{who}: the id must be the leaderboard's name for it, as lowercase letters, digits and dashes"
        ));
    }
    if m.mark.is_empty() || m.mark.chars().count() > 3 {
        p.push(format!("{who}: the mark must be 1 to 3 characters"));
    }
    for (field, text) in [
        ("name", m.name),
        ("maker", m.maker),
        ("summary", m.summary),
        ("cost", m.cost),
    ] {
        if text.trim().is_empty() {
            p.push(format!("{who}: needs a {field}"));
        }
    }
    if m.sources.is_empty() {
        p.push(format!("{who}: needs at least one source"));
    }
    for k in m.sources {
        if !known(k.0) {
            p.push(format!("{who}: cites \"{k}\", which isn't in data/sources"));
        }
    }
    p
}

fn agent(a: &Agent, known: impl Fn(&str) -> bool, apps: &[App]) -> Vec<String> {
    let who = format!("data/agents/{}.json", a.id);
    let mut p = vec![];
    if !slug_id(a.id.0) {
        p.push(format!("{who}: the id must be lowercase letters, digits and dashes"));
    }
    if a.mark.is_empty() || a.mark.chars().count() > 3 {
        p.push(format!("{who}: the mark must be 1 to 3 characters"));
    }
    if a.apps.is_empty() {
        p.push(format!("{who}: say where you talk to it under \"apps\""));
    }
    if a.sources.is_empty() {
        p.push(format!("{who}: needs at least one source"));
    }
    for k in a.sources {
        if !known(k.0) {
            p.push(format!("{who}: cites \"{k}\", which isn't in data/sources"));
        }
    }
    if a.plans.is_empty() {
        p.push(format!("{who}: needs at least one plan, even a free one"));
    }
    if a.plans.windows(2).any(|w| w[0].monthly_usd > w[1].monthly_usd) {
        p.push(format!("{who}: list the plans from cheapest to dearest"));
    }
    for plan in a.plans {
        if !price_ok(plan.monthly_usd) {
            p.push(format!("{who}: {} price must be a number, 0 or more", plan.name));
        }
    }
    if let Some(id) = a.app {
        match apps.iter().find(|x| x.id == id) {
            None => p.push(format!("{who}: names the app \"{id}\", which isn't in data/apps")),
            Some(app) => {
                for plan in a.plans {
                    let listed = if plan.monthly_usd == 0.0 {
                        app.free_tier.is_some()
                    } else {
                        app.paid_tiers
                            .iter()
                            .any(|t| t.name == plan.name && t.monthly_usd == plan.monthly_usd)
                    };
                    if !listed {
                        p.push(format!(
                            "{who}: {} at ${} isn't a plan of data/apps/{id}.json",
                            plan.name, plan.monthly_usd
                        ));
                    }
                }
            }
        }
    }
    if let Some(c) = a.code
        && (c.license.is_empty() || !https(c.url.0))
    {
        p.push(format!("{who}: open code needs a licence and an https link"));
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use shapes::{BuilderPlan, Every, Grant, List, Text, Unit};

    fn plan(name: &'static str, monthly: f64, grants: &'static [Grant]) -> BuilderPlan {
        BuilderPlan {
            name: Text(name),
            monthly_usd: monthly,
            yearly_usd: None,
            per_seat: false,
            grants: List(grants),
            note: None,
        }
    }
    const CREDITS: &[Grant] = &[Grant {
        amount: 100.0,
        unit: Unit::Credits,
        every: Every::Month,
    }];
    fn maker(plans: &'static [BuilderPlan]) -> Builder {
        Builder {
            id: Text("maker"),
            name: Text("Maker"),
            maker: Text("Maker"),
            mark: Text("M"),
            summary: Text("Builds apps."),
            includes: List(&[]),
            plans: List(plans),
            note: None,
            sources: List(&[Text("MAKER_PRICING")]),
        }
    }
    #[test]
    fn a_sound_builder_passes() {
        let plans = vec![plan("Free", 0.0, &[]), plan("Pro", 25.0, CREDITS)].leak();
        assert!(builder(&maker(plans), |k| k == "MAKER_PRICING").is_empty());
    }
    #[test]
    fn builder_slips_are_caught() {
        const NOTHING: &[Grant] = &[Grant {
            amount: 0.0,
            unit: Unit::Usd,
            every: Every::Once,
        }];
        let plans = vec![plan("Pro", 25.0, &[]), plan("Free", 0.0, &[])].leak();
        let found = builder(&maker(plans), |_| false).join("\n");
        assert!(found.contains("cheapest to dearest"), "{found}");
        assert!(found.contains("Pro is paid"), "{found}");
        assert!(found.contains("isn't in data/sources"), "{found}");
        let mut dear = plan("Pro", 20.0, NOTHING);
        dear.yearly_usd = Some(24.0);
        let found = builder(&maker(vec![dear].leak()), |_| true).join("\n");
        assert!(found.contains("can't be more") && found.contains("above 0"), "{found}");
    }
    fn helper(plans: &'static [shapes::AgentPlan], app: Option<&'static str>) -> Agent {
        Agent {
            id: Text("helper"),
            name: Text("Helper"),
            maker: Text("Maker"),
            mark: Text("H"),
            summary: Text("Does errands."),
            runs: shapes::Runs::Cloud,
            apps: List(&[Text("Web")]),
            plans: List(plans),
            app: app.map(Text),
            code: None,
            regions: Text("Anywhere."),
            asks: Text("Before paying."),
            good_for: Text("Errands."),
            sources: List(&[Text("MAKER")]),
        }
    }
    fn tier(name: &'static str, monthly: f64) -> shapes::AgentPlan {
        shapes::AgentPlan {
            name: Text(name),
            monthly_usd: monthly,
            note: None,
        }
    }
    #[test]
    fn a_sound_agent_passes() {
        let plans = vec![tier("Free", 0.0), tier("Power", 20.0)].leak();
        assert!(agent(&helper(plans, None), |k| k == "MAKER", &[]).is_empty());
    }
    #[test]
    fn agent_slips_are_caught() {
        let plans = vec![tier("Power", 20.0), tier("Free", 0.0)].leak();
        let mut a = helper(plans, Some("nowhere"));
        a.mark = Text("FOUR");
        a.code = Some(shapes::Code {
            license: Text("MIT"),
            url: Text("http://example.com"),
        });
        let found = agent(&a, |_| false, &[]).join("\n");
        for slip in [
            "cheapest to dearest",
            "1 to 3",
            "isn't in data/sources",
            "isn't in data/apps",
            "https link",
        ] {
            assert!(found.contains(slip), "{slip}: {found}");
        }
    }
    fn a_voice() -> Media {
        Media {
            id: Text("eleven-v4-turbo"),
            name: Text("Eleven v4 Turbo"),
            maker: Text("ElevenLabs"),
            mark: Text("EL"),
            makes: shapes::Makes::Voice,
            summary: Text("A fast voice model."),
            apps: List(&[]),
            cost: Text("$0.04 per 1,000 characters."),
            sources: List(&[Text("MAKER")]),
        }
    }
    #[test]
    fn a_sound_media_model_passes() {
        assert!(media(&a_voice(), |k| k == "MAKER").is_empty());
    }
    #[test]
    fn media_slips_are_caught() {
        let mut m = a_voice();
        m.id = Text("Eleven v4");
        m.mark = Text("");
        m.cost = Text(" ");
        let found = media(&m, |_| false).join("\n");
        for slip in ["lowercase", "1 to 3", "needs a cost", "isn't in data/sources"] {
            assert!(found.contains(slip), "{slip}: {found}");
        }
    }
    #[test]
    fn notes_to_self_are_caught() {
        assert!(note_to_self("No token price; the price field is left blank.").is_some());
        assert!(note_to_self("Re-read the shards before publishing.").is_some());
        assert!(note_to_self("Costs $1 an hour.").is_none());
        assert!(note_to_self("Numbers on the pages read differently.").is_some());
        assert!(note_to_self("A photo of mastodons").is_none());
    }
    #[test]
    fn dates_are_checked() {
        assert!(iso("2026-12-18") && !iso("2026-13-01") && !iso("26-12-18") && !iso("2026-12-1x"));
    }
}
