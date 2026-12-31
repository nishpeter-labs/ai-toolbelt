//! A leaderboard's top entries drawn as bars, the picks lit, for the pages that pick from a board.
use crate::bits::out;
use facts::{Board, board_source};
use maud::{Html, html};
use rules::{
    picks::margin,
    words::{date, trim},
};

/// Entries drawn from each board.
pub const SHOWN: usize = 10;

/// A board's score for one entry.
pub fn score(b: &Board, key: &str) -> Option<f64> {
    b.scores.iter().find(|(k, _)| *k == *key).map(|(_, s)| *s)
}

/// A score as the board means it. A board where lower is better measures error rates, so its scores are shares.
pub fn value(b: &Board, s: f64) -> String {
    if b.lower_is_better { format!("{s:.2}%") } else { trim(s) }
}

/// An entry's name as the board writes it, when the board gives one.
pub fn label(b: &Board, key: &str) -> Option<&'static str> {
    b.labels.iter().find(|(k, _)| *k == *key).map(|(_, l)| l.0)
}

/// How many entries at the top are too close to the first to call: within the board's margin of it.
fn level_at_top(b: &Board) -> usize {
    let Some((_, first)) = b.scores.first() else {
        return 0;
    };
    let gap = |s: f64| if b.lower_is_better { s - first } else { first - s };
    b.scores.iter().take_while(|(_, s)| gap(*s) <= margin(b) + 1e-9).count()
}

/// The top entries as bars. Bars start from just past the last one shown, so the gaps that decide a pick are
/// visible; the numbers are the board's own. On a board where lower is better, the best entry has the longest bar.
pub fn bars(b: &Board, lit: &[&str], name: impl Fn(&str) -> (String, Option<String>)) -> Html {
    let shown = &b.scores[..b.scores.len().min(SHOWN)];
    let top = shown.iter().map(|(_, s)| *s).fold(f64::MIN, f64::max);
    let low = shown.iter().map(|(_, s)| *s).fold(f64::MAX, f64::min);
    let spread = (top - low).max(f64::EPSILON);
    let width = |s: f64| {
        let reach = if b.lower_is_better { top - s } else { s - low };
        (reach + spread / 6.0) / (spread * 7.0 / 6.0) * 100.0
    };
    let page = board_source(&b.source);
    let level = level_at_top(b);
    html! {
        figure.coding-board {
            ol {
                @for (key, s) in shown {
                    @let (text, href) = name(key);
                    li.is-lit[lit.contains(&key.0)] {
                        span.coding-bar-name {
                            @if let Some(h) = href { a href=(h) { (text) } } @else { (text) }
                        }
                        span.coding-bar style={ "--w:" (trim(width(*s))) "%" } {
                            b { (value(b, *s)) }
                        }
                    }
                }
            }
            figcaption {
                @if let Some(s) = page { (out(&s.url, html! { (s.title.0) })) } @else { (b.name.0) }
                ", read "
                (date(&b.read))
                ". "
                @if b.lower_is_better { "Lower is better." } @else { "Higher is better." }
                @if level > 1 {
                    " The top " (level) " are within " (trim(margin(b)))
                    @if b.lower_is_better { " percentage points" } @else { " points" }
                    " of each other, too close to call."
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use facts::{BOARDS, List, Text};

    fn board(scores: &'static [(Text, f64)], lower_is_better: bool) -> Board {
        Board {
            scores: List(scores),
            margin: Some(20.0),
            lower_is_better,
            ..BOARDS[0]
        }
    }

    #[test]
    fn entries_within_the_margin_of_the_first_are_too_close_to_call() {
        let b = board(&[(Text("a"), 1360.0), (Text("b"), 1342.0), (Text("c"), 1300.0)], false);
        assert_eq!(level_at_top(&b), 2);
        let b = board(&[(Text("a"), 1.0), (Text("b"), 30.0)], true);
        assert_eq!(level_at_top(&b), 1, "lower is better, and 29 points worse is clear");
    }

    #[test]
    fn the_best_entry_has_the_longest_bar() {
        for lower in [false, true] {
            let scores: &'static [(Text, f64)] = if lower {
                &[(Text("best"), 1.0), (Text("worst"), 3.0)]
            } else {
                &[(Text("best"), 3.0), (Text("worst"), 1.0)]
            };
            let drawn = bars(&board(scores, lower), &[], |k| (k.into(), None)).into_string();
            let widths: Vec<&str> = drawn
                .split("--w:")
                .skip(1)
                .map(|w| w.split('%').next().unwrap())
                .collect();
            assert_eq!(widths, ["100", "14.286"], "lower is better: {lower}");
        }
    }
}
