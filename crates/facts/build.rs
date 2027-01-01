//! Reads `data/`, checks it, and writes it out as Rust constants.
#[path = "checks.rs"]
mod checks;
use serde::de::DeserializeOwned;
use shapes::{
    Advice, Agent, AgentGuide, App, BenchTable, Board, Build, Builder, Change, Chip, Conflict, Dates, Device, FitBuild,
    Fits, Format, Hardware, Input, Job, List, LocalModel, LocalSource, LocalTool, Media, Model, OpenRate, Pick, Plan,
    Plans, Pool, Preset, Question, Reading, Run, Shortlist, Source, Term, Text, Tool, ToolPick,
};
use std::{
    collections::BTreeMap,
    env,
    fmt::Debug,
    fs,
    path::{Path, PathBuf},
};

struct Facts {
    root: PathBuf,
    problems: Vec<String>,
    out: String,
}

impl Facts {
    /// One file, or a problem that names the file and the field.
    fn read<T: DeserializeOwned>(&mut self, file: &str) -> Option<T> {
        let text = match fs::read_to_string(self.root.join(file)) {
            Ok(text) => text,
            Err(e) => {
                self.problems.push(format!("data/{file}: {e}"));
                return None;
            }
        };
        let mut json = serde_json::Deserializer::from_str(&text);
        serde_path_to_error::deserialize(&mut json)
            .map_err(|e| {
                let (field, what) = (e.path().to_string(), e.inner().to_string());
                self.problems.push(if field == "." {
                    format!("data/{file}: {what}")
                } else {
                    format!("data/{file}, {field}: {what}")
                });
            })
            .ok()
    }
    /// Every file in a folder, in the order its _order.json gives.
    fn folder<T: DeserializeOwned>(&mut self, dir: &str, name: impl Fn(&T) -> String) -> Vec<T> {
        let order: Vec<String> = self.read(&format!("{dir}/_order.json")).unwrap_or_default();
        let mut files: Vec<String> = fs::read_dir(self.root.join(dir))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|f| f.file_name().to_str()?.strip_suffix(".json").map(String::from))
            .filter(|f| f != "_order")
            .collect();
        files.sort();
        for f in files.iter().filter(|f| !order.contains(f)) {
            self.problems
                .push(format!("data/{dir}/{f}.json isn't listed in data/{dir}/_order.json"));
        }
        let mut items = Vec::new();
        for f in order {
            let Some(item) = self.read::<T>(&format!("{dir}/{f}.json")) else {
                continue;
            };
            let named = name(&item);
            if named != f {
                self.problems.push(format!(
                    "data/{dir}/{f}.json should be named {named}.json, after what's inside it"
                ));
            }
            items.push(item);
        }
        items
    }
    /// A file that maps keys to facts.
    fn keyed<T: DeserializeOwned>(&mut self, file: &str) -> BTreeMap<String, T> {
        self.read(file).unwrap_or_default()
    }
    fn list<T: DeserializeOwned>(&mut self, file: &str) -> Vec<T> {
        self.read(file).unwrap_or_default()
    }

    fn write(&mut self, name: &str, kind: &str, value: &impl Debug) {
        self.out += &format!("pub static {name}: {kind} = {value:?};\n");
    }
    fn write_list<T: Debug>(&mut self, name: &str, kind: &str, items: &[T]) {
        self.out += &format!("pub static {name}: &[{kind}] = &{items:?};\n");
    }
    fn write_keyed<T: Debug>(&mut self, name: &str, kind: &str, items: &BTreeMap<String, T>) {
        self.out += &format!(
            "pub static {name}: &[(&str, {kind})] = &{:?};\n",
            items.iter().collect::<Vec<_>>()
        );
    }
}

use checks::slug;

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Costs {
    kwh_cents: f64,
    cad_per_usd: f64,
    open_rates: Vec<OpenRate>,
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Chips {
    chips: Vec<Chip>,
    sources: BTreeMap<String, LocalSource>,
}

/// The browser tests build with `TEST_PRICE_CHANGE` set to a day, which gives the first general model with prices a
/// second price from then, doubled. A price still to come can then be tested whatever the calendar says. Visitors'
/// builds never set it, and the data is checked before it's added.
fn ahead_for_tests(models: &mut [Model]) {
    println!("cargo::rerun-if-env-changed=TEST_PRICE_CHANGE");
    let Ok(day) = env::var("TEST_PRICE_CHANGE") else { return };
    let m = models
        .iter_mut()
        .find(|m| {
            m.kind == shapes::ModelKind::General && m.retired.is_none() && m.prices.is_some_and(|p| !p.is_empty())
        })
        .expect("TEST_PRICE_CHANGE needs a general model with prices");
    let prices = m.prices.unwrap().0;
    let last = prices[prices.len() - 1];
    assert!(
        *last.from < *day,
        "TEST_PRICE_CHANGE must be after every price in data/models"
    );
    let doubled = shapes::Price {
        from: Text(day.leak()),
        input: last.input * 2.0,
        output: last.output * 2.0,
        cached: last.cached.map(|c| c * 2.0),
        batch_out: last.batch_out.map(|b| b * 2.0),
    };
    m.prices = Some(List([prices, &[doubled]].concat().leak()));
}

fn main() {
    let root = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../data");
    println!("cargo::rerun-if-changed={}", root.display());
    let mut f = Facts {
        root,
        problems: vec![],
        out: String::new(),
    };

    let dates: Option<Dates> = f.read("dates.json");
    let apps: Vec<App> = f.folder("apps", |a: &App| a.id.to_string());
    let tools: Vec<Tool> = f.folder("tools", |t: &Tool| t.id.to_string());
    let builders: Vec<Builder> = f.folder("builders", |b: &Builder| b.id.to_string());
    let agents: Vec<Agent> = f.folder("agents", |a: &Agent| a.id.to_string());
    let guides: Vec<AgentGuide> = f.folder("guides", |g: &AgentGuide| g.agent.to_string());
    let media: Vec<Media> = f.folder("media", |m: &Media| m.id.to_string());
    let mut models: Vec<Model> = f.folder("models", |m: &Model| slug(&m.name));
    let local: Vec<LocalModel> = f.folder("local/models", |m: &LocalModel| m.id.to_string());
    let hardware: Vec<Hardware> = f.folder("local/hardware", |h: &Hardware| h.id.to_string());
    let jobs: Vec<Job> = f.list("jobs.json");
    let advice: BTreeMap<String, Advice> = f.keyed("advice.json");
    let picks: Vec<Pick> = f.list("picks.json");
    let boards: Vec<Board> = f.folder("boards", |b: &Board| b.board.to_string());
    let board_sources: BTreeMap<String, Source> = f.keyed("sources/boards.json");
    // A job with a shortlist has a page.
    let shortlists: Vec<Shortlist> = picks
        .iter()
        .filter(|p| !p.models.is_empty())
        .map(|p| Shortlist {
            id: p.job,
            name: p.label,
            lead: p.lead,
            advice: p.advice,
            models: p.models,
        })
        .collect();
    let changes: Vec<Change> = f.list("changelog.json");
    let terms: Vec<Term> = f.list("glossary.json");
    let mut sources: BTreeMap<String, Source> = f.keyed("sources/models.json");
    sources.extend(f.keyed("sources/apps.json"));
    sources.extend(f.keyed("sources/tools.json"));
    sources.extend(f.keyed("sources/builders.json"));
    sources.extend(f.keyed("sources/agents.json"));
    sources.extend(f.keyed("sources/media.json"));
    let runs: Vec<Run> = f.list("local/runs.json");
    let questions: Vec<Question> = f.list("local/faq.json");
    let mut local_sources: BTreeMap<String, LocalSource> = f.keyed("local/sources.json");
    let chips: Option<Chips> = f.read("local/chips.json");
    let costs: Option<Costs> = f.read("local/costs.json");
    let local_tools: Vec<LocalTool> = f.folder("local/tools", |t: &LocalTool| t.id.to_string());
    let research: BTreeMap<String, LocalSource> = f.keyed("local/research-sources.json");
    let tables: Vec<BenchTable> = f.folder("benchmarks/tables", |t: &BenchTable| t.id.to_string());
    let conflicts: Vec<Conflict> = f.list("benchmarks/conflicts.json");
    let reading: Vec<Reading> = f.list("benchmarks/reading-list.json");

    for a in &apps {
        let tiers = a
            .free_tier
            .iter()
            .map(|t| ("Free", t.sources, t.allowance.sources))
            .chain(a.paid_tiers.iter().map(|t| (t.name.0, t.sources, t.allowance.sources)));
        for (tier, own, limits) in tiers {
            if limits.is_empty() {
                f.problems.push(format!(
                    "data/apps/{}.json: {tier} needs a source for its allowance",
                    a.id
                ));
            }
            for key in own.into_iter().chain(limits) {
                if !sources.contains_key(key.0) {
                    f.problems.push(format!(
                        "data/apps/{}.json: {tier} cites \"{key}\", which isn't in data/sources",
                        a.id
                    ));
                }
            }
        }
    }
    for m in &models {
        for key in m.sources {
            if !sources.contains_key(key.0) {
                f.problems.push(format!(
                    "data/models/{}.json cites \"{key}\", which isn't in data/sources",
                    slug(&m.name)
                ));
            }
        }
    }

    if let (Some(dates), Some(chips), Some(costs)) = (&dates, &chips, &costs) {
        let found = checks::check(&checks::All {
            dates,
            apps: &apps,
            tools: &tools,
            builders: &builders,
            agents: &agents,
            media: &media,
            models: &models,
            local: &local,
            hardware: &hardware,
            jobs: &jobs,
            advice: &advice,
            picks: &picks,
            boards: &boards,
            board_sources: &board_sources,
            changes: &changes,
            sources: &sources,
            runs: &runs,
            questions: &questions,
            local_sources: &local_sources,
            research: &research,
            chips: &chips.chips,
            chip_sources: &chips.sources,
            open_rates: &costs.open_rates,
            local_tools: &local_tools,
            tables: &tables,
            reading: &reading,
        });
        f.problems.extend(found);
    }
    if !f.problems.is_empty() {
        for p in &f.problems {
            println!("cargo::error={p}");
        }
        std::process::exit(1);
    }
    let (chips, costs) = (chips.unwrap(), costs.unwrap());
    local_sources.extend(chips.sources);

    f.write("DATES", "Dates", &dates.unwrap());
    f.write_list("APPS", "App", &apps);
    let plans: Vec<Plans> = apps
        .iter()
        .map(|a| Plans {
            id: a.id,
            name: a.name,
            bundle: a.bundle.map(|b| b.name),
            features: a.features,
            feature_note: a.feature_note,
            free_note: a.free_tier.and_then(|t| t.includes.first().copied()),
            source: a.sources.first().and_then(|k| sources.get(k.0).copied()),
            plans: List(
                a.free_tier
                    .iter()
                    .map(|t| Plan {
                        name: Text("Free"),
                        price: 0.0,
                        allowance: t.allowance,
                    })
                    .chain(a.paid_tiers.into_iter().map(|t| Plan {
                        name: t.name,
                        price: t.monthly_usd,
                        allowance: t.allowance,
                    }))
                    .collect::<Vec<_>>()
                    .leak(),
            ),
        })
        .collect();
    f.write_list("PLANS", "Plans", &plans);
    // The sources that back up those plans and the advice for each task.
    let backing: BTreeMap<String, Source> = plans
        .iter()
        .flat_map(|a| a.plans)
        .flat_map(|p| p.allowance.sources)
        .chain(advice.values().flat_map(|a| a.sources))
        .filter_map(|k| Some((k.to_string(), *sources.get(k.0)?)))
        .collect();
    f.write_keyed("PLAN_SOURCES", "Source", &backing);
    f.write_list("TOOLS", "Tool", &tools);
    // The tool and model each task's advice suggests, written out from its pick so the two can't disagree.
    let tool_picks: BTreeMap<String, ToolPick> = advice
        .values()
        .filter_map(|a| a.pick)
        .filter_map(|job| {
            let x = picks.iter().find(|x| x.job == job)?;
            let (tool, model) = x.pick?.0.split_once('/')?;
            let t = tools.iter().find(|t| t.id == tool)?;
            let m = models.iter().find(|m| slug(&m.name) == model)?;
            let name = Text(format!("{} with {}", t.name.0.split(" (").next()?, m.name).leak());
            Some((
                job.to_string(),
                ToolPick {
                    tool: t.id,
                    model: Text(model),
                    name,
                    why: x.why?,
                    also: x.also,
                },
            ))
        })
        .collect();
    f.write_keyed("TOOL_PICKS", "ToolPick", &tool_picks);
    f.write_list("BUILDERS", "Builder", &builders);
    for g in &guides {
        let who = format!("data/guides/{}.json", g.agent);
        if !agents.iter().any(|a| a.id == g.agent) {
            f.problems.push(format!("{who}: \"{}\" isn't in data/agents", g.agent));
        }
        let cited = g
            .starts
            .iter()
            .map(|x| x.source)
            .chain(g.abilities.iter().map(|x| x.source));
        for k in g
            .sources
            .iter()
            .copied()
            .chain(cited)
            .chain(g.releases.iter().map(|r| r.source))
        {
            if !sources.contains_key(k.0) {
                f.problems
                    .push(format!("{who}: cites \"{k}\", which isn't in data/sources"));
            }
        }
        for r in g.releases.0 {
            if r.date.len() != 10 || r.date.as_bytes()[4] != b'-' {
                f.problems
                    .push(format!("{who}: release {} needs its date as YYYY-MM-DD", r.version));
            }
        }
    }
    f.write_list("AGENTS", "Agent", &agents);
    f.write_list("GUIDES", "AgentGuide", &guides);
    f.write_list("MEDIA", "Media", &media);
    ahead_for_tests(&mut models);
    f.write_list("MODELS", "Model", &models);
    f.write_list("LOCAL_MODELS", "LocalModel", &local);
    let text = |s: String| Text(s.leak());
    let fits: Vec<Fits> = local
        .iter()
        .map(|m| {
            let mut builds: Vec<&Build> = m.builds.into_iter().collect();
            builds.sort_by(|a, b| a.pref.total_cmp(&b.pref));
            Fits {
                id: m.id,
                name: m.name,
                lab: m.lab,
                good_for: m.good_for,
                min_gb: m.min_gb,
                total_b: m.total_b,
                active_b: m.active_b,
                ctx: m.ctx,
                tasks: m.tasks,
                images: m.inputs.contains(&Input::Image),
                needs_projector: !m.arch.to_lowercase().contains("encoder-free"),
                kv_per8k: m.kv_per8k,
                builds: List(
                    builds
                        .into_iter()
                        .map(|b| FitBuild {
                            id: b.id,
                            label: b.label,
                            low_bit: ["IQ1", "IQ2", "Q2"]
                                .iter()
                                .any(|q| b.quant.to_uppercase().starts_with(q)),
                            repo: b.repo,
                            download_gb: b.download_gb,
                            includes_projector: b.includes_projector,
                            nvfp4: b.format == Format::Nvfp4,
                            runtimes: b.runtimes,
                            only_on: b.only_on,
                            ollama_tag: b.ollama_tag,
                            vendor_target: b.vendor_target,
                            vendor_min: b.vendor_min,
                            needs: b.needs,
                            sources: List(
                                b.ev.src
                                    .into_iter()
                                    .filter_map(|k| local_sources.get(k.0).copied())
                                    .collect::<Vec<_>>()
                                    .leak(),
                            ),
                        })
                        .collect::<Vec<_>>()
                        .leak(),
                ),
            }
        })
        .collect();
    f.write_list("FITS", "Fits", &fits);
    // The memory a person would name: a card's own, or everything a shared machine has.
    let presets: Vec<Preset> = hardware
        .iter()
        .filter(|h| !h.split_pools)
        .map(|h| Preset {
            id: h.id,
            name: text(h.name.to_string()),
            device: h.device,
            usable: h.usable_gb,
            bandwidth: h.bandwidth_gbs,
            watts: h.watts.map(|w| w.value),
            gb: h
                .pools
                .into_iter()
                .find(|p| h.device == Device::Gpu && p.kind == Pool::Vram)
                .map_or_else(
                    || {
                        h.pools
                            .into_iter()
                            .map(|p| p.gb * f64::from(p.count.unwrap_or(1)))
                            .sum()
                    },
                    |p| p.gb,
                ),
        })
        .collect();
    f.write_list("PRESETS", "Preset", &presets);
    f.write_list("HARDWARE", "Hardware", &hardware);
    f.write_list("JOBS", "Job", &jobs);
    f.write_keyed("ADVICE", "Advice", &advice);
    f.write_list("SHORTLISTS", "Shortlist", &shortlists);
    f.write_list("PICKS", "Pick", &picks);
    f.write_list("BOARDS", "Board", &boards);
    f.write_keyed("BOARD_SOURCES", "Source", &board_sources);
    f.write_list("CHANGES", "Change", &changes);
    f.write_list("GLOSSARY", "Term", &terms);
    f.write_keyed("SOURCES", "Source", &sources);
    f.write_keyed("LOCAL_SOURCES", "LocalSource", &local_sources);
    let offers: BTreeMap<String, &str> = hardware
        .iter()
        .filter_map(|h| h.offer.src)
        .filter_map(|key| Some((key.0.to_string(), local_sources.get(key.0)?.url.0)))
        .collect();
    f.write_keyed("OFFER_URLS", "&str", &offers);
    f.write_list("RUNS", "Run", &runs);
    f.write_list("LOCAL_FAQ", "Question", &questions);
    f.write_list("CHIPS", "Chip", &chips.chips);
    f.write_list("OPEN_RATES", "OpenRate", &costs.open_rates);
    f.write_list("LOCAL_TOOLS", "LocalTool", &local_tools);
    f.write_keyed("RESEARCH_SOURCES", "LocalSource", &research);
    f.write_list("TABLES", "BenchTable", &tables);
    // Just the names, so a page that links to a table doesn't carry every table.
    f.out += &format!(
        "pub static TABLE_IDS: &[&str] = &{:?};\n",
        tables.iter().map(|t| t.id.0).collect::<Vec<_>>()
    );
    f.write_list("CONFLICTS", "Conflict", &conflicts);
    f.write_list("READING", "Reading", &reading);
    f.out += &format!(
        "pub const KWH_CENTS: f64 = {:?};\npub const CAD_PER_USD: f64 = {:?};\n",
        costs.kwh_cents, costs.cad_per_usd
    );
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("facts.rs"), f.out).unwrap();
}
