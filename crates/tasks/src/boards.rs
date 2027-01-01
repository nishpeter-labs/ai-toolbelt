//! Reads each leaderboard into data/boards/ (`npm run boards`). Artificial Analysis's numbers come from the data its
//! own pages carry, and Arena's from the dataset it publishes. A board that can't be read keeps its last reading.
use crate::{Result, fetch};
use facts::{BOARDS, Board, Day};
use rules::models::slug;
use serde_json::Value;
use std::fs;

/// Entries kept from each board. Enough for any pick, and small enough to read in a pull request.
const KEPT: usize = 30;

/// One line of a board: its name, score and release day.
type Entry = (String, f64, Option<String>);
/// One line as kept: its name as a file name, score, release day, and its name as the board writes it.
type Kept = (String, f64, Option<String>, String);

pub fn run() -> Result {
    let today = Day::today().iso();
    let mut missed = vec![];
    // A board read by hand has no data to fetch; `npm run fresh` asks for it like any other.
    for b in BOARDS.iter().filter(|b| !b.by_hand) {
        let best = best_first(read(&b.board), b.lower_is_better);
        // A page that changed its shape gives nothing, or next to it.
        if best.len() < 5 {
            missed.push(b.name.0);
            continue;
        }
        println!("{}: {} leads with {}", b.name, best[0].0, number(best[0].1));
        let file = crate::root().join(format!("data/boards/{}.json", b.board));
        fs::write(file, written(b, &today, &best))?;
    }
    if missed.is_empty() {
        Ok(())
    } else {
        Err(format!("Couldn’t read: {}. The last readings stay.", missed.join(", ")).into())
    }
}

fn read(board: &str) -> Vec<Entry> {
    let aa = |path: &str| page_data(&fetch(&format!("https://artificialanalysis.ai/{path}")));
    match board {
        "aa-text" => language(&aa("models")),
        "aa-image" => arena_rows(&aa("image/leaderboard/text-to-image")),
        "aa-video" => arena_rows(&aa("video/leaderboard/text-to-video")),
        "aa-voice" => arena_rows(&aa("text-to-speech/leaderboard/provider-voice")),
        "aa-transcription" => transcription(&aa("speech-to-text/non-streaming")),
        "arena-webdev" => dataset("webdev"),
        "arena-image" => dataset("text_to_image"),
        "arena-video" => dataset("text_to_video"),
        _ => vec![],
    }
}

/// The data a Next.js page streams to the browser, joined up: a run of `self.__next_f.push([1,"…"])` calls.
fn page_data(html: &str) -> String {
    html.split("self.__next_f.push([1,")
        .skip(1)
        .filter_map(|part| first_value(part)?.as_str().map(String::from))
        .collect()
}
/// The JSON value `text` starts with, whatever follows it.
fn first_value(text: &str) -> Option<Value> {
    serde_json::Deserializer::from_str(text).into_iter().next()?.ok()
}
/// Every object in `text` that begins with `start`.
fn objects<'a>(text: &'a str, start: &'a str) -> impl Iterator<Item = Value> + 'a {
    text.match_indices(start).filter_map(|(at, _)| first_value(&text[at..]))
}

/// Artificial Analysis lists a language model once for each effort setting, under one release.
fn language(text: &str) -> Vec<Entry> {
    objects(text, "{\"id\":\"")
        .filter_map(|o| {
            let name = o["release"]["name"].as_str().or(o["shortName"].as_str())?;
            let released = o["releaseDate"].as_str().map(String::from);
            Some((name.into(), o["intelligenceIndex"].as_f64()?, released))
        })
        .collect()
}
/// Its image, video and voice arenas. The overall ranking comes first, then one for each category, each from rank 1.
fn arena_rows(text: &str) -> Vec<Entry> {
    let first = "{\"formatted\":{\"rank\":1,";
    let end = text.match_indices(first).nth(1).map_or(text.len(), |(at, _)| at);
    objects(&text[..end], "{\"formatted\":{\"rank\":")
        .filter_map(|o| {
            let v = &o["values"];
            let released = v["releaseDate"].as_str().map(String::from);
            Some((v["name"].as_str()?.into(), v["elo"].as_f64()?, released))
        })
        .collect()
}
/// Its transcription models, by the share of words they get wrong, in percent.
fn transcription(text: &str) -> Vec<Entry> {
    objects(text, "{\"id\":\"")
        .filter_map(|o| {
            let wrong = o["aaWerIndex"].as_f64()? * 100.0;
            let released = o["model"]["releaseDate"].as_str().map(String::from);
            Some((o["name"].as_str()?.into(), wrong, released))
        })
        .collect()
}
/// One of Arena's leaderboards, from the dataset it publishes under CC BY 4.0.
fn dataset(name: &str) -> Vec<Entry> {
    let url = format!(
        "https://datasets-server.huggingface.co/rows?dataset=lmarena-ai%2Fleaderboard-dataset&config={name}\
            &split=latest&offset=0&length=100"
    );
    rows(&serde_json::from_str(&fetch(&url)).unwrap_or_default())
}
fn rows(answer: &Value) -> Vec<Entry> {
    answer["rows"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|r| &r["row"])
        .filter(|r| r["category"] == "overall")
        .filter_map(|r| Some((r["model_name"].as_str()?.into(), r["rating"].as_f64()?, None)))
        .collect()
}

/// Each model once, at its best setting, named as in data/models: "GPT-6.3 Astra (Max)" is "gpt-6-3-astra".
fn best_first(mut all: Vec<Entry>, lower_is_better: bool) -> Vec<Kept> {
    all.retain(|e| e.1 > 0.0);
    all.sort_by(|a, b| {
        if lower_is_better {
            a.1.total_cmp(&b.1)
        } else {
            b.1.total_cmp(&a.1)
        }
    });
    let mut out: Vec<Kept> = vec![];
    for (name, score, released) in all {
        let label = name.split(" (").next().unwrap_or(&name).trim().to_string();
        let key = slug(&label);
        if !key.is_empty() && !out.iter().any(|o| o.0 == key) {
            out.push((key, score, released, label));
        }
    }
    out.truncate(KEPT);
    out
}

/// Whole points for ratings in the thousands, and two decimals for the rest.
fn number(v: f64) -> String {
    if v >= 500.0 {
        format!("{v:.0}")
    } else {
        format!("{v:.2}")
    }
}

/// The board's file. Its margin was set by hand, so it stays.
fn written(b: &Board, today: &str, best: &[Kept]) -> String {
    let pairs = |lines: Vec<String>| format!("{{\n    {}\n  }}", lines.join(",\n    "));
    let mut fields = vec![
        format!("\"board\": \"{}\"", b.board),
        format!("\"name\": \"{}\"", b.name),
        format!("\"read\": \"{today}\""),
        format!("\"source\": \"{}\"", b.source),
        format!("\"margin\": {}", b.margin.map_or("null".into(), |m| m.to_string())),
    ];
    if b.lower_is_better {
        fields.push("\"lowerIsBetter\": true".into());
    }
    if b.by_hand {
        fields.push("\"byHand\": true".into());
    }
    let scores = best.iter().map(|e| format!("\"{}\": {}", e.0, number(e.1))).collect();
    fields.push(format!("\"scores\": {}", pairs(scores)));
    let days: Vec<String> = best
        .iter()
        .filter_map(|e| Some(format!("\"{}\": \"{}\"", e.0, e.2.as_ref()?)))
        .collect();
    if !days.is_empty() {
        fields.push(format!("\"released\": {}", pairs(days)));
    }
    // The board's own names, for the pages that draw it: "GPT Image 2.6 Sunburst", not "gpt-image-2-6-sunburst".
    let labels = best
        .iter()
        .map(|e| format!("\"{}\": {}", e.0, serde_json::Value::from(e.3.as_str())))
        .collect();
    fields.push(format!("\"labels\": {}", pairs(labels)));
    format!("{{\n  {}\n}}\n", fields.join(",\n  "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_gives_its_overall_ranking() {
        // A page arrives in pieces that can split anywhere, and its categories follow the overall ranking.
        let row = |rank: u32, name: &str, elo: f64| {
            format!(
                "{{\"formatted\":{{\"rank\":{rank},\"elo\":\"1\"}},\"values\":{{\"name\":\"{name}\",\"elo\":{elo},\
                    \"releaseDate\":\"2026-12-16\"}}}}"
            )
        };
        let data = format!(
            "x:[[null,[{},{}]],[\"physics\",[{}]]]",
            row(1, "Clip 2 (720p)", 1259.5),
            row(2, "Other", 1200.0),
            row(1, "Other", 1445.0),
        );
        let (a, b) = data.split_at(70);
        let push = |s: &str| format!("<script>self.__next_f.push([1,{}])</script>", Value::from(s));
        let day = Some("2026-12-16".to_string());
        assert_eq!(
            arena_rows(&page_data(&(push(a) + &push(b)))),
            [
                ("Clip 2 (720p)".into(), 1259.5, day.clone()),
                ("Other".into(), 1200.0, day)
            ]
        );
        assert!(arena_rows(&page_data("<p>Come back later</p>")).is_empty());
    }

    #[test]
    fn each_model_counts_once_at_its_best() {
        let e = |name: &str, score: f64| (name.to_string(), score, None);
        let all = vec![
            e("GPT-6.3 Astra (Low)", 38.6),
            e("Other", 50.0),
            e("GPT-6.3 Astra (Max)", 61.5),
        ];
        let names = |low: bool| {
            best_first(all.clone(), low)
                .into_iter()
                .map(|x| (x.0, x.1))
                .collect::<Vec<_>>()
        };
        assert_eq!(names(false), [("gpt-6-3-astra".into(), 61.5), ("other".into(), 50.0)]);
        assert_eq!(
            best_first(all.clone(), false)[0].3,
            "GPT-6.3 Astra",
            "the board's own name is kept"
        );
        assert_eq!(names(true)[0], ("gpt-6-3-astra".into(), 38.6));
    }
}
