//! The page, as functions that return HTML. The build calls them to write it, and the browser to redraw it, so the
//! two can't disagree.
use maud::{DOCTYPE, Html, html};

const MOST: u32 = 12;
const EACH: u32 = 18;

/// What the visitor has chosen. Everything the page shows follows from it.
pub struct Dinner {
    people: u32,
}

impl Dinner {
    /// From the address, such as `?people=4`. Anything missing or wrong falls back to two people.
    pub fn read(query: &str) -> Self {
        let people = query
            .trim_start_matches('?')
            .split('&')
            .find_map(|pair| pair.strip_prefix("people="))
            .and_then(|n| n.parse().ok())
            .unwrap_or(2);
        Self {
            people: people.clamp(1, MOST),
        }
    }

    /// The address that opens the page like this again.
    pub fn address(&self) -> String {
        ["/?people=", &self.people.to_string()].concat()
    }

    /// What a button's `data-set` does.
    pub fn change(&mut self, key: &str) {
        match key {
            "more" => self.people = MOST.min(self.people + 1),
            "fewer" => self.people = 1.max(self.people - 1),
            _ => {}
        }
    }

    fn cost(&self) -> u32 {
        self.people * EACH
    }
}

/// The part that changes.
pub fn view(dinner: &Dinner) -> Html {
    html! {
        p aria-live="polite" {
            "For " (dinner.people) @if dinner.people == 1 { " person" } @else { " people" } ": "
            strong { "$" (dinner.cost()) }
        }
        button type="button" data-set="fewer" { "Fewer" }
        button type="button" data-set="more" { "More" }
    }
}

/// The whole page, as the build writes it.
pub fn page() -> String {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { "What dinner costs" }
                script type="module" src="/loader.js" {}
            }
            body {
                main {
                    h1 { "What dinner costs" }
                    div #tool { (view(&Dinner::read(""))) }
                }
            }
        }
    }
    .into_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_opens_the_same_dinner() {
        assert_eq!(Dinner::read("?people=4").address(), "/?people=4");
        assert_eq!(Dinner::read("?people=4").cost(), 72);
    }

    #[test]
    fn a_broken_address_still_opens() {
        for (query, people) in [("", 2), ("?people=lots", 2), ("?people=0", 1), ("?people=99", MOST)] {
            assert_eq!(Dinner::read(query).people, people, "{query}");
        }
    }

    #[test]
    fn the_buttons_stop_at_the_ends() {
        let mut one = Dinner::read("?people=1");
        one.change("fewer");
        assert_eq!(one.people, 1);
        let mut full = Dinner::read("?people=12");
        full.change("more");
        assert_eq!(full.people, MOST);
    }
}
