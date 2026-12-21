//! What needs re-reading, and why. `npm run fresh` prints it.
use crate::{
    models::retired,
    picks,
    prices::steps,
    review::HOLDS,
    words::{date, rate},
};
use facts::{BOARDS, Board, CHANGES, DATES, Day, MODELS, Model, ModelKind, News, PICKS, Pick, SHORTLISTS, source};

/// Days each kind of fact may go without being re-read. Leaderboards, and the video and image models they rank, move
/// fastest, then prices and plans. Hardware and the models you run yourself change slowest.
pub struct Limits {
    pub boards: i64,
    pub prices: i64,
    pub evidence: i64,
    pub local: i64,
    pub score: i64,
    pub ahead: i64,
}
pub const LIMITS: Limits = Limits {
    boards: 7,
    prices: 14,
    evidence: 21,
    local: 30,
    score: 10,
    ahead: 10,
};

/// Something due now, or coming up soon.
#[derive(Debug, PartialEq)]
pub struct Check {
    pub due: bool,
    pub what: String,
    pub how: String,
}

pub fn checks(today: &str) -> Vec<Check> {
    let mut out = vec![];
    let mut add = |due: bool, what: String, how: String| out.push(Check { due, what, how });
    let age = |iso: &str| Day::of(today) - Day::of(iso);
    let soon = |iso: &str| iso > today && Day::of(iso) - Day::of(today) <= LIMITS.ahead;
    let page = |key: Option<&str>| {
        key.and_then(source)
            .map_or("the maker’s own page".to_string(), |s| s.url.0.to_string())
    };
    let name = |id: &str| {
        MODELS
            .iter()
            .find(|m| m.id == id)
            .map_or(id.to_string(), |m| m.name.0.to_string())
    };

    for (last, limit, what, how) in [
        (
            DATES.full_review.0,
            LIMITS.prices,
            "API prices were",
            "Re-read each price page, then set fullReview in data/dates.json. Run `npm run fresh -- --online` to \
                compare scores.",
        ),
        (
            DATES.apps.0,
            LIMITS.prices,
            "App plans were",
            "Re-read each plan page, then set apps in data/dates.json.",
        ),
        (
            DATES.tools.0,
            LIMITS.prices,
            "Coding tools’ plans were",
            "Re-read each tool’s pages, then set tools in data/dates.json.",
        ),
        (
            DATES.local.0,
            LIMITS.local,
            "Local AI models, builds and hardware prices were",
            "Re-read them, then set local in data/dates.json.",
        ),
        (
            DATES.evidence.0,
            LIMITS.evidence,
            "Benchmark tables and sources were",
            "Check for new release posts, then set evidence in data/dates.json.",
        ),
    ] {
        let days = age(last);
        if days >= limit {
            add(true, format!("{what} last read {days} days ago"), how.into());
        }
    }

    for s in steps() {
        if soon(&s.from) {
            let tier = s.tier.map_or(String::new(), |t| format!(" ({t})"));
            add(
                false,
                format!(
                    "{}{tier} changes to {} / {} on {}",
                    s.model.name,
                    rate(s.after[0]),
                    rate(s.after[1]),
                    date(&s.from)
                ),
                format!(
                    "The site switches by itself. Confirm the new price on {}",
                    page(s.model.price_source.map(|k| k.0))
                ),
            );
        }
    }
    for m in MODELS {
        if let Some(day) = m.retired
            && soon(day.0)
        {
            add(
                false,
                format!("{} retires on {}", m.name, date(day.0)),
                format!(
                    "It leaves the lists by itself. Confirm the date, and that {} replaces it.",
                    m.superseded.map_or(String::new(), |id| name(id.0))
                ),
            );
        }
    }
    for c in CHANGES {
        if c.kind == News::Upcoming && soon(c.date.0) && c.models.is_empty() {
            add(
                false,
                format!("{} ({})", c.title, date(c.date.0)),
                "Confirm it happened, and update the entry.".into(),
            );
        }
    }
    for (key, _) in HOLDS {
        add(
            true,
            format!("\"{key}\" is on hold"),
            "Check the fact, then remove it from HOLDS in crates/rules/src/review.rs.".into(),
        );
    }

    for m in MODELS.iter().filter(|m| !retired(m, today)) {
        if let Some(day) = m.released
            && m.kind == ModelKind::General
            && m.aa.is_none()
            && (LIMITS.score..90).contains(&age(day.0))
        {
            add(
                true,
                format!(
                    "{} still has no independent score, {} days after release",
                    m.name,
                    age(day.0)
                ),
                "Look for it on artificialanalysis.ai.".into(),
            );
        }
    }
    for s in SHORTLISTS {
        for id in s.models {
            let Some(m) = MODELS.iter().find(|m| m.id == *id) else {
                continue;
            };
            if let Some(next) = m.superseded
                && !retired(m, today)
            {
                add(
                    true,
                    format!(
                        "The {} shortlist still suggests {}, which {} replaced",
                        s.name.to_lowercase(),
                        m.name,
                        name(next.0)
                    ),
                    "Decide whether the newer model takes its place in data/picks.json.".into(),
                );
            }
        }
    }
    out.extend(board_checks(BOARDS, today));
    out.extend(pick_reviews(PICKS, BOARDS, MODELS, today));
    out.extend(hand_picks(PICKS, today));
    // What's due first, then what's coming.
    out.sort_by_key(|c| !c.due);
    out
}

/// Leaderboards that haven't been read lately.
fn board_checks(boards: &[Board], today: &str) -> Vec<Check> {
    let days = |b: &Board| Day::of(today) - Day::of(&b.read);
    boards
        .iter()
        .filter(|b| days(b) >= LIMITS.boards)
        .map(|b| Check {
            due: true,
            what: format!("{} was last read {} days ago", b.name, days(b)),
            how: if b.by_hand {
                "It publishes no data, so read its chart on the page and update the scores and \"read\" by hand.".into()
            } else {
                "Run `npm run boards`.".into()
            },
        })
        .collect()
}

/// Picks made by hand, with no board to watch them, are looked at again as often as prices.
fn hand_picks(picks: &[Pick], today: &str) -> Vec<Check> {
    picks
        .iter()
        .filter(|p| p.board.is_none())
        .filter_map(|p| Some((p, p.pick?, p.decided?)))
        .filter(|(_, _, day)| Day::of(today) - Day::of(day) >= LIMITS.prices)
        .map(|(p, ours, day)| Check {
            due: true,
            what: format!("The pick for {}, {ours}, was decided on {}", p.label, date(&day)),
            how: "Read its source again, then confirm it or change it, and set \"decided\" in data/picks.json.".into(),
        })
        .collect()
}

/// Picks a leaderboard no longer backs. It only lists them: a pick changes when someone edits data/picks.json.
fn pick_reviews(picks: &[Pick], boards: &[Board], models: &[Model], today: &str) -> Vec<Check> {
    let due = |what: String, how: String| Check { due: true, what, how };
    let mut out = vec![];
    for p in picks {
        let (Some(ours), Some(on)) = (p.pick, p.board) else {
            continue;
        };
        let board = boards.iter().find(|b| b.board == on).map_or(on.0, |b| b.name.0);
        let read = format!("Read {board}, then edit data/picks.json if it deserves the job.");
        if let Some(c) = picks::review(p, boards, models, today) {
            out.push(due(
                format!(
                    "Pick review, {}: {} leads {ours} by {:.1} on {board}",
                    p.label, c.model, c.lead
                ),
                read.clone(),
            ));
        }
        if let Some(c) = picks::missing(p, boards, models) {
            out.push(due(
                format!(
                    "{} leads {ours} by {:.1} on {board}, and isn’t on the site",
                    c.model, c.lead
                ),
                "Add it to data/models if anyone can use it. Until then it can’t be picked.".into(),
            ));
        }
        if picks::lapsed(p, boards, models, today) {
            out.push(due(
                format!(
                    "{ours}, the pick for {}, isn’t on {board} or can’t be used now",
                    p.label
                ),
                read,
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use facts::{List, MustHave, Text};
    fn later(iso: &str, n: i64) -> String {
        Day::from_days(Day::of(iso).days() + n).iso()
    }

    #[test]
    fn each_kind_falls_due_on_its_own_limit() {
        assert_eq!((LIMITS.prices, LIMITS.local), (14, 30));
        for (last, limit, kind) in [
            (DATES.full_review.0, LIMITS.prices, "API prices"),
            (DATES.apps.0, LIMITS.prices, "App plans"),
            (DATES.tools.0, LIMITS.prices, "Coding tools"),
            (DATES.local.0, LIMITS.local, "Local AI"),
            (DATES.evidence.0, LIMITS.evidence, "Benchmark tables"),
        ] {
            let due = |day: &str| checks(day).iter().any(|c| c.due && c.what.starts_with(kind));
            assert!(!due(&later(last, limit - 1)), "{kind}: too early");
            assert!(due(&later(last, limit)), "{kind}: not listed on its day");
        }
    }

    #[test]
    fn a_board_falls_due_after_a_week() {
        assert_eq!(LIMITS.boards, 7);
        let board = BOARDS[0];
        assert!(board_checks(&[board], &later(&board.read, 6)).is_empty());
        let due = board_checks(&[board], &later(&board.read, 7));
        assert!(due[0].what.ends_with("last read 7 days ago"));
    }

    /// A made-up challenger becomes a pick review only once it leads by more than the margin, and has been public a
    /// week or leads a second board as well. Finding one never changes the pick.
    #[test]
    fn a_challenger_needs_a_clear_lead_and_a_week() {
        let today = "2026-12-19";
        let model = |name: &'static str, released: &str| Model {
            name: Text(name),
            released: Some(Text(released.to_string().leak())),
            retired: None,
            restricted: false,
            ..*MODELS.iter().find(|m| m.prices.is_some()).unwrap()
        };
        let board = |id: &'static str, scores: Vec<(Text, f64)>| Board {
            board: Text(id),
            name: Text(id),
            read: Text(today),
            source: Text(id),
            margin: None,
            lower_is_better: false,
            by_hand: false,
            scores: List(scores.leak()),
            released: List(&[]),
            labels: List(&[]),
        };
        let pick = Pick {
            job: Text("frontend"),
            label: Text("Front-end"),
            lead: Text(""),
            advice: Text(""),
            models: List(&[]),
            board: Some(Text("web")),
            must_have: List(&[MustHave::PriceKnown, MustHave::PublicAccess]),
            pick: Some(Text("our-pick")),
            of: None,
            runner_up: None,
            decided: Some(Text("2026-12-01")),
            why: Some(Text("First.")),
            also: None,
            source: None,
        };
        // Our pick scores 1,000. What does the list say about a newcomer, this old and this far ahead?
        let listed = |days: i64, lead: f64, second_board: bool| {
            let models = [model("Our Pick", "2026-01-01"), model("Newcomer", &later(today, -days))];
            let other = if second_board { "newcomer" } else { "our-pick" };
            let boards = [
                board(
                    "web",
                    vec![(Text("newcomer"), 1000.0 + lead), (Text("our-pick"), 1000.0)],
                ),
                board("text", vec![(Text(other), 60.0)]),
            ];
            pick_reviews(&[pick], &boards, &models, today)
                .into_iter()
                .map(|c| c.what)
                .collect::<Vec<_>>()
        };
        let review = vec!["Pick review, Front-end: newcomer leads our-pick by 20.1 on web".to_string()];

        assert_eq!(listed(7, 20.1, false), review, "past the margin and public a week");
        assert!(listed(7, 20.0, false).is_empty(), "exactly the margin isn't past it");
        assert!(listed(6, 20.1, false).is_empty(), "six days isn't a week");
        assert_eq!(listed(0, 20.1, true), review, "new today, but a second board agrees");
        assert!(
            listed(0, 5.0, true).is_empty(),
            "two boards agree, but the lead is small"
        );
        assert_eq!(pick.pick, Some(Text("our-pick")), "the pick itself never changes");
    }

    #[test]
    fn a_challenger_must_be_one_people_can_use() {
        let today = "2026-12-19";
        let base = *MODELS.iter().find(|m| m.prices.is_some()).unwrap();
        let ours = Model {
            name: Text("Our Pick"),
            released: Some(Text("2026-01-01")),
            retired: None,
            restricted: false,
            ..base
        };
        let rival = Model {
            name: Text("Rival"),
            ..ours
        };
        let board = Board {
            board: Text("errors"),
            name: Text("Errors"),
            read: Text(today),
            source: Text("errors"),
            margin: Some(0.2),
            lower_is_better: true,
            by_hand: false,
            scores: List(&[(Text("rival"), 1.5), (Text("our-pick"), 2.0)]),
            released: List(&[]),
            labels: List(&[]),
        };
        let pick = Pick {
            board: Some(Text("errors")),
            must_have: List(&[MustHave::PriceKnown, MustHave::PublicAccess]),
            pick: Some(Text("our-pick")),
            ..PICKS[0]
        };
        let say = |models: &[Model], day: &str| {
            pick_reviews(&[pick], &[board], models, day)
                .into_iter()
                .map(|c| c.what)
                .collect::<Vec<_>>()
                .join("; ")
        };
        assert!(
            say(&[ours, rival], today).contains("rival leads our-pick by 0.5"),
            "a lower error rate wins"
        );
        let closed = Model {
            restricted: true,
            ..rival
        };
        let free = Model { prices: None, ..rival };
        let gone = Model {
            retired: Some(Text("2026-12-18")),
            ..rival
        };
        for m in [closed, free, gone] {
            assert_eq!(say(&[ours, m], today), "");
        }
        assert!(
            say(&[ours], today).contains("isn’t on the site"),
            "a leader we don't list is still named"
        );
        assert!(
            say(&[rival], today).contains("can’t be used now"),
            "a pick that's gone is named"
        );
    }

    #[test]
    fn coming_price_changes_and_retirements_are_announced() {
        for s in steps() {
            let soon = |day: &str| checks(day).iter().any(|c| !c.due && c.what.starts_with(s.model.name.0));
            assert!(soon(&later(&s.from, -LIMITS.ahead)), "{} {}", s.model.name, s.from);
            assert!(!soon(&s.from), "{} {}", s.model.name, s.from);
        }
        for m in MODELS {
            if let Some(day) = m.retired {
                assert!(
                    checks(&later(day.0, -2))
                        .iter()
                        .any(|c| c.what.starts_with(&format!("{} retires", m.name))),
                    "{}",
                    m.name
                );
            }
        }
    }

    #[test]
    fn a_pick_by_hand_comes_back_after_two_weeks() {
        let pick = Pick {
            board: None,
            of: Some(facts::Of::Builder),
            pick: Some(Text("maker")),
            decided: Some(Text("2026-12-01")),
            ..PICKS[0]
        };
        assert!(hand_picks(&[pick], "2026-12-14").is_empty(), "13 days is still fresh");
        let due = hand_picks(&[pick], "2026-12-15");
        assert_eq!(due.len(), 1);
        assert!(
            due[0].what.contains("maker") && due[0].what.contains("1 Dec 2026"),
            "{}",
            due[0].what
        );
    }

    #[test]
    fn a_board_read_by_hand_says_how_to_read_it() {
        let read = |by_hand: bool| Board {
            read: Text("2026-12-01"),
            by_hand,
            ..BOARDS[0]
        };
        let how = |b: Board| board_checks(&[b], "2026-12-19").remove(0).how;
        assert_eq!(how(read(false)), "Run `npm run boards`.");
        assert!(how(read(true)).contains("by hand"));
    }
}
