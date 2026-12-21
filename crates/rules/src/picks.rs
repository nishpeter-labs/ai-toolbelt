//! Which model a leaderboard says is best for a job, and whether that's enough to look at our pick again. Nothing here
//! changes a pick: `npm run fresh` lists what it finds, and a pick changes only when someone edits data/picks.json.
use crate::models::{retired, slug};
use facts::{Board, Day, Model, MustHave, Pick};

/// Points ahead that count as better, on a board that doesn't set its own.
const MARGIN: f64 = 20.0;
/// Days a model has to have been public, unless a second board agrees.
const SETTLED: i64 = 7;

/// A model that may deserve a job more than the one we picked.
#[derive(Debug, PartialEq)]
pub struct Challenger {
    pub model: String,
    pub lead: f64,
}

fn margin(b: &Board) -> f64 {
    b.margin.unwrap_or(MARGIN)
}
fn score(b: &Board, model: &str) -> Option<f64> {
    b.scores.iter().find(|(name, _)| *name == *model).map(|(_, s)| *s)
}
/// How far `a` is ahead of `b`. An error rate is better when it's lower.
fn ahead(board: &Board, a: f64, b: f64) -> f64 {
    if board.lower_is_better { b - a } else { a - b }
}
/// The best entry that `counts`.
fn leader(b: &Board, counts: impl Fn(&str) -> bool) -> Option<(&'static str, f64)> {
    let mut best: Option<(&'static str, f64)> = None;
    for (name, s) in b.scores {
        if counts(name) && best.is_none_or(|(_, top)| ahead(b, *s, top) > 0.0) {
            best = Some((name.0, *s));
        }
    }
    best
}
/// The model a board names. A board of coding tools names the tool too, as "claude-code/claude-fable-5-2".
fn listed<'a>(models: &'a [Model], name: &str) -> Option<&'a Model> {
    let model = name.rsplit_once('/').map_or(name, |(_, m)| m);
    models.iter().find(|m| slug(&m.name) == model)
}
/// Whether a model is on the site and has everything the job needs.
fn qualifies(pick: &Pick, models: &[Model], name: &str, today: &str) -> bool {
    listed(models, name).is_some_and(|m| {
        pick.must_have.iter().all(|need| match need {
            MustHave::PriceKnown => m.prices.is_some(),
            MustHave::PublicAccess => !m.restricted && !retired(m, today),
        })
    })
}

/// The model to consider instead of our pick: it leads the job's board by more than the margin, and it's either been
/// public a week or leads a second board too.
pub fn review(pick: &Pick, boards: &[Board], models: &[Model], today: &str) -> Option<Challenger> {
    let ours = pick.pick?;
    let board = boards.iter().find(|b| Some(b.board) == pick.board)?;
    let counts = |name: &str| qualifies(pick, models, name, today);
    let (name, top) = leader(board, counts)?;
    let lead = ahead(board, top, score(board, &ours)?);
    let settled = listed(models, name)
        .and_then(|m| m.released)
        .is_some_and(|day| Day::of(today) - Day::of(&day) >= SETTLED)
        || boards
            .iter()
            .any(|b| b.board != board.board && leader(b, counts).is_some_and(|(first, _)| first == name));
    (name != ours.0 && lead > margin(board) && settled).then(|| Challenger {
        model: name.into(),
        lead,
    })
}

/// A model that leads the job's board by more than the margin but isn't on the site, so nothing else about it is known.
pub fn missing(pick: &Pick, boards: &[Board], models: &[Model]) -> Option<Challenger> {
    let board = boards.iter().find(|b| Some(b.board) == pick.board)?;
    let (name, top) = leader(board, |_| true)?;
    let lead = ahead(board, top, score(board, &pick.pick?)?);
    (listed(models, name).is_none() && lead > margin(board)).then(|| Challenger {
        model: name.into(),
        lead,
    })
}
/// Our pick has dropped off its board, or no longer has what the job needs.
pub fn lapsed(pick: &Pick, boards: &[Board], models: &[Model], today: &str) -> bool {
    let (Some(ours), Some(on)) = (pick.pick, pick.board) else {
        return false;
    };
    !qualifies(pick, models, &ours, today)
        || boards
            .iter()
            .find(|b| b.board == on)
            .is_none_or(|b| score(b, &ours).is_none())
}

#[cfg(test)]
mod tests {
    use super::*;
    use facts::{BOARDS, List, MODELS, PICKS, Text};

    #[test]
    fn a_board_of_tools_is_read_by_the_model_each_one_runs() {
        let model = MODELS
            .iter()
            .find(|m| m.prices.is_some() && !m.restricted && m.retired.is_none() && m.released.is_some())
            .unwrap();
        let ours: &'static str = format!("tool-a/{}", slug(&model.name)).leak();
        let rival: &'static str = format!("tool-b/{}", slug(&model.name)).leak();
        let board = Board {
            board: Text("tools"),
            scores: List(vec![(Text(rival), 60.0), (Text(ours), 50.0)].leak()),
            margin: Some(2.0),
            by_hand: true,
            ..BOARDS[0]
        };
        let pick = Pick {
            board: Some(Text("tools")),
            must_have: List(&[MustHave::PublicAccess]),
            pick: Some(Text(ours)),
            ..PICKS[0]
        };
        let today = "2099-01-01";
        assert!(
            !lapsed(&pick, &[board], MODELS, today),
            "the model behind the tool is on the site"
        );
        let c = review(&pick, &[board], MODELS, today).expect("a tool ten points ahead is worth a look");
        assert_eq!((c.model.as_str(), c.lead), (rival, 10.0));
    }
}
