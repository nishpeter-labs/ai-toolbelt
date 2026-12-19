//! Plain answers built from the same data and rules the pages use. The pages show them, and the build writes the
//! same text into structured data and llms-full.txt, so what a search engine or an assistant reads matches the page.
use crate::local_kit::{installed, machine};
use facts::{Device, FITS, Fits, HARDWARE, Hardware, LOCAL_MODELS, LocalModel, LocalTask};
use rules::{
    local::{Machine, Pace, SIZES, Verdict, Want, gb, judge, runtime_name, speed},
    say,
};

pub const SHORT_CHAT: Want = Want {
    task: LocalTask::Chat,
    ctx: 8192,
    runtime: None,
};
const MAC_NOTE: &str = "macOS keeps about a quarter of memory for itself by default";
pub fn fits_of(m: &LocalModel) -> &'static Fits {
    FITS.iter().find(|f| f.id == m.id).unwrap_or(&FITS[0])
}
pub fn model_of(f: &Fits) -> &'static LocalModel {
    LOCAL_MODELS.iter().find(|m| m.id == f.id).unwrap_or(&LOCAL_MODELS[0])
}
/// A model's least memory is in doubt while any of its downloads is on hold.
pub fn memory_hold(id: &str) -> bool {
    let key = say!("build/", id, "--");
    rules::review::HOLDS.iter().any(|(k, _)| k.starts_with(&key))
}
/// Passes at a short chat with a 3-bit or better build: what we call "runs".
pub fn runs_well(v: &Verdict) -> bool {
    v.fit.passes() && !v.build.is_some_and(|b| b.low_bit)
}
pub fn mac(gb: u32) -> Machine {
    Machine {
        device: Device::Mac,
        gb: gb.into(),
        reserve: None,
        preset: None,
    }
}
pub fn sized(device: Device, gb: u32) -> Machine {
    Machine {
        device,
        gb: gb.into(),
        reserve: None,
        preset: None,
    }
}

/// The smallest memory size on which the model runs well, up to `max` GB.
pub fn smallest_fit(m: &LocalModel, device: Device, max: f64) -> Option<(u32, Verdict)> {
    SIZES.into_iter().filter(|s| f64::from(*s) <= max).find_map(|gb| {
        let v = judge(fits_of(m), &sized(device, gb), &SHORT_CHAT);
        runs_well(&v).then_some((gb, v))
    })
}
fn largest_of(device: Device) -> f64 {
    HARDWARE
        .iter()
        .filter(|h| h.device == device)
        .map(installed)
        .fold(0.0, f64::max)
}
pub fn ollama_tag(m: &LocalModel) -> Option<&'static str> {
    fits_of(m).builds.iter().find_map(|b| b.ollama_tag.map(|t| t.0))
}
fn permissive(license: &str) -> bool {
    license.starts_with("Apache-2.0") || license.starts_with("MIT")
}

/// One paragraph: how much memory, which Mac and which graphics card, licence, and the Ollama command.
pub fn model_answer(m: &LocalModel) -> String {
    let (mac_fit, gpu) = (
        smallest_fit(m, Device::Mac, largest_of(Device::Mac)),
        smallest_fit(m, Device::Gpu, largest_of(Device::Gpu)),
    );
    let mut parts = vec![];
    if memory_hold(&m.id) {
        parts.push("The minimum memory estimate is under review. Check the other builds below.".to_string());
    } else if let Some(min) = m.min_gb {
        parts.push(say!(
            m.name.0,
            "’s smallest build needs about ",
            gb(min),
            " GB of memory for a short chat."
        ));
        parts.push(match (&mac_fit, &gpu) {
            (Some(a), Some(b)) => say!(
                "It runs on a Mac with ",
                a.0.to_string(),
                " GB or more, or a graphics card with ",
                b.0.to_string(),
                " GB of VRAM or more."
            ),
            (Some(a), None) => say!(
                "It runs on a Mac with ",
                a.0.to_string(),
                " GB or more; no single graphics card in our list has enough memory."
            ),
            (None, Some(b)) => say!(
                "It runs on a graphics card with ",
                b.0.to_string(),
                " GB of VRAM or more; no Mac in our list runs it well."
            ),
            (None, None) => "No single Mac or graphics card in our list runs a 3-bit or better build of it.".into(),
        });
    } else {
        parts.push(say!(
            m.name.0,
            " needs server-class hardware: no build in our catalog runs it on one Mac or one graphics card."
        ));
    }
    parts.push(say!("Licence: ", m.license.0, "."));
    if let Some(t) = ollama_tag(m) {
        parts.push(say!("In Ollama: `ollama run ", t, "`."));
    }
    parts.join(" ")
}

/// Four questions people ask about a model, answered from its data.
pub fn model_faq(m: &LocalModel) -> Vec<(String, String)> {
    let n = m.name.0;
    let f = fits_of(m);
    let mac_fit = smallest_fit(m, Device::Mac, largest_of(Device::Mac));
    let tag = ollama_tag(m);
    let mut runtimes: Vec<facts::Runtime> = vec![];
    for b in f.builds {
        for r in b.runtimes {
            if !runtimes.contains(r) {
                runtimes.push(*r);
            }
        }
    }
    let memory = if memory_hold(&m.id) {
        "The minimum memory estimate is under review.".to_string()
    } else {
        match m.min_gb {
            None => say!(
                "No build in our catalog runs ",
                n,
                " on a single computer; it needs server hardware or several graphics cards."
            ),
            Some(min) => say!(
                "About ",
                gb(min),
                " GB for its smallest practical build at a short (8K-token) context, counting the conversation and the \
                    app’s own working memory.",
                m.kv_per8k.map_or_else(
                    || " Longer contexts need more.".to_string(),
                    |kv| say!(" Each extra 8K tokens of context adds about ", gb(kv), " GB.")
                )
            ),
        }
    };
    let on_mac = if let Some((size, _)) = &mac_fit {
        say!(
            "Yes. An Apple silicon Mac with ",
            size.to_string(),
            " GB of memory or more runs a 3-bit or better build for a short chat. ",
            MAC_NOTE,
            ", so a ",
            size.to_string(),
            " GB Mac has about ",
            gb(mac(*size).usable()),
            " GB for the model."
        )
    } else {
        say!(
            "Not well on a single Mac in our list: no size runs a 3-bit or better build of ",
            n,
            " for a short chat."
        )
    };
    let apps = if runtimes.is_empty() {
        say!("No build of ", n, " has a confirmed app yet.")
    } else {
        [
            match tag {
                Some(t) => say!("Yes, in Ollama: `ollama run ", t, "`."),
                None if runtimes.contains(&facts::Runtime::Ollama) => {
                    "Ollama can run its GGUF builds from Hugging Face.".into()
                }
                None => "There’s no Ollama build in our catalog.".into(),
            },
            (if runtimes.contains(&facts::Runtime::LmStudio) {
                "LM Studio can load its GGUF builds."
            } else {
                "There’s no LM Studio build in our catalog."
            })
            .into(),
            say!(
                "Builds in our catalog run in ",
                runtimes.iter().map(|r| runtime_name(*r)).collect::<Vec<_>>().join(", "),
                "."
            ),
        ]
        .join(" ")
    };
    let commercial = if permissive(&m.license) {
        say!(
            n,
            " is released under ",
            m.license.0,
            ", which allows commercial use",
            if m.license.contains("AUP") || m.aup_url.is_some() {
                ", subject to its acceptable-use policy"
            } else {
                ""
            },
            "."
        )
    } else {
        say!(
            n,
            " is released under the ",
            m.license.0,
            ". Read its terms before using it in a business: licences like this can limit commercial use or add \
                conditions."
        )
    };
    vec![
        (say!("How much memory does ", n, " need?"), memory),
        (say!("Can ", n, " run on a Mac?"), on_mac),
        (say!("Does ", n, " work with Ollama or LM Studio?"), apps),
        (say!("Can I use ", n, " commercially?"), commercial),
    ]
}

/// What each size of Mac can run, largest models first.
pub fn memory_tiers() -> Vec<(u32, f64, Vec<&'static LocalModel>)> {
    SIZES
        .into_iter()
        .map(|gb| {
            let pc = mac(gb);
            let mut good: Vec<&'static LocalModel> = LOCAL_MODELS
                .iter()
                .filter(|m| runs_well(&judge(fits_of(m), &pc, &SHORT_CHAT)))
                .collect();
            rules::sort(&mut good, |a, b| {
                b.total_b.unwrap_or(0.0).total_cmp(&a.total_b.unwrap_or(0.0))
            });
            (gb, pc.usable(), good.into_iter().take(2).collect())
        })
        .collect()
}

/// Every model that runs well on this machine, biggest first.
pub fn machine_fits(h: &Hardware) -> Vec<Verdict> {
    let Some(pc) = machine(h) else { return vec![] };
    let mut all: Vec<Verdict> = FITS
        .iter()
        .map(|f| judge(f, &pc, &SHORT_CHAT))
        .filter(runs_well)
        .collect();
    rules::sort(&mut all, |a, b| {
        b.model
            .total_b
            .unwrap_or(0.0)
            .total_cmp(&a.model.total_b.unwrap_or(0.0))
    });
    all
}
/// "measured at 41 tokens/s" or "at an estimated 20–32 tokens/s (about reading speed)".
pub fn pace_words(v: &Verdict, bandwidth: Option<f64>) -> String {
    if let Some(r) = v.run {
        return say!(", measured at ", rules::local::gb(r.decode_tps), " tokens/s");
    }
    match v.build.and_then(|b| speed(v.model, b, bandwidth)) {
        Some(s) => say!(" at an estimated ", s.words(), " (", Pace::of(s.middle()).feels(), ")"),
        None => String::new(),
    }
}
/// One paragraph for a machine: usable memory, the biggest model, and the best picks for chat and coding.
pub fn machine_answer(h: &Hardware) -> String {
    let Some(pc) = machine(h) else {
        return say!(
            "The ",
            h.name.0,
            " splits its memory across separate pools, so what it can run depends on how a model is spread across \
                them. Check the picker with your exact setup."
        );
    };
    let fits = machine_fits(h);
    let mut parts = vec![say!(
        "The ",
        h.name.0,
        " has about ",
        gb(pc.usable()),
        " GB of memory a model can use (",
        pc.why().trim_end_matches('.'),
        ")."
    )];
    if fits.is_empty() {
        parts.push("None of the models in our catalog runs well on it at a 3-bit or better build.".into());
        return parts.join(" ");
    }
    parts.push(say!(
        "It runs ",
        fits.len().to_string(),
        " of the ",
        LOCAL_MODELS.len().to_string(),
        " open models in our catalog; the biggest is ",
        fits[0].model.name.0,
        "."
    ));
    // The first of the highest scorers, in the order above.
    let best = |task: LocalTask| {
        fits.iter()
            .filter(|v| v.model.tasks.contains(&task) && model_of(v.model).aa.is_some())
            .fold(None::<&Verdict>, |top, v| match top {
                Some(t)
                    if model_of(t.model).aa.map_or(0.0, |s| s.score)
                        >= model_of(v.model).aa.map_or(0.0, |s| s.score) =>
                {
                    Some(t)
                }
                _ => Some(v),
            })
    };
    let said = |v: &Verdict| say!(v.model.name.0, pace_words(v, h.bandwidth_gbs));
    match (best(LocalTask::Chat), best(LocalTask::Coding)) {
        (Some(c), Some(k)) if c.model.id == k.model.id => {
            parts.push(say!("Highest-scoring for chat and coding: ", said(c), "."));
        }
        (c, k) => {
            if let Some(c) = c {
                parts.push(say!("Highest-scoring for chat: ", said(c), "."));
            }
            if let Some(k) = k {
                parts.push(say!("Highest-scoring for coding: ", said(k), "."));
            }
        }
    }
    parts.join(" ")
}

/// Troubleshooting on the setup page. Backticks mark commands.
pub const SETUP_FIXES: [(&str, &str); 4] = [
    (
        "It won’t load, or says it’s out of memory",
        "Choose a smaller build of the same model, or keep the context at 8K. Close other big apps first.",
    ),
    (
        "It’s very slow",
        "Run `ollama ps`: if it shows a CPU share, part of the model didn’t fit in graphics memory. Use a smaller \
            build or a shorter context, and make sure your graphics driver is installed.",
    ),
    (
        "“Model not found”",
        "Check the tag’s spelling against the model’s page. For a local model, use a tag without “cloud” in it; cloud \
            tags run on Ollama’s servers.",
    ),
    (
        "It forgets the start of a long chat",
        "The context is full. Raise it in the app’s settings, but only as far as your memory allows: longer contexts \
            need more memory.",
    ),
];
pub const SETUP_PROMPT: &str = "Reply with the number of days in a week and one sentence explaining it.";
/// The default setup path (Ollama, a starter model) as steps.
pub fn quick_setup(m: &LocalModel) -> Vec<(&'static str, String)> {
    vec![
        (
            "Install Ollama",
            "Download Ollama from ollama.com for Mac or Windows (or follow its Linux instructions) and open it once."
                .into(),
        ),
        (
            "Download and start the model",
            ollama_tag(m).map_or_else(
                || say!("Download ", m.name.0, "."),
                |t| say!("Run `ollama run ", t, "`. The first run downloads the model."),
            ),
        ),
        (
            "Check it’s using your graphics",
            "Run `ollama ps`. The PROCESSOR column should say “100% GPU”.".into(),
        ),
        (
            "Run the quick test",
            say!("Send: “", SETUP_PROMPT, "” It works if the answer says 7."),
        ),
    ]
}

/// Models for the same job that need less memory, and more: the best scorer one size down and one size up.
pub fn alternatives(m: &LocalModel) -> (Option<&'static LocalModel>, Option<&'static LocalModel>) {
    let tier = |gb: f64| {
        SIZES
            .iter()
            .position(|s| f64::from(*s) * 0.75 >= gb * 1.1)
            .map_or(-1, |i| i as i32)
    };
    if memory_hold(&m.id) {
        return (None, None);
    }
    let Some(task) = m.tasks.first() else {
        return (None, None);
    };
    let pool: Vec<&'static LocalModel> = LOCAL_MODELS
        .iter()
        .filter(|x| {
            x.id != m.id && !memory_hold(&x.id) && x.tasks.contains(task) && x.min_gb.is_some_and(|g| tier(g) >= 0)
        })
        .collect();
    let best = |list: Vec<&'static LocalModel>| {
        list.into_iter().max_by(|a, b| {
            a.aa.map_or(-1.0, |s| s.score)
                .total_cmp(&b.aa.map_or(-1.0, |s| s.score))
                .then(a.min_gb.unwrap_or(0.0).total_cmp(&b.min_gb.unwrap_or(0.0)))
        })
    };
    let t = m.min_gb.map_or(-1, tier);
    let here = if t < 0 { SIZES.len() as i32 } else { t };
    let at = |x: &LocalModel| tier(x.min_gb.unwrap_or(0.0));
    let below: Vec<_> = pool.iter().copied().filter(|x| at(x) < here).collect();
    let above: Vec<_> = if t >= 0 {
        pool.iter().copied().filter(|x| at(x) > here).collect()
    } else {
        vec![]
    };
    let near_below = below.iter().map(|x| at(x)).max().unwrap_or(-1);
    let near_above = above.iter().map(|x| at(x)).min().unwrap_or(SIZES.len() as i32);
    (
        best(below.into_iter().filter(|x| at(x) == near_below).collect()),
        best(above.into_iter().filter(|x| at(x) == near_above).collect()),
    )
}
