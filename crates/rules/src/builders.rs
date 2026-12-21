//! App builders in money: what each plan hands out, and what a credit or a million tokens costs at its price.
//! Makers count in their own units, so a plan's price divided by what it gives is the one way to compare them.
use crate::words::{grouped, money, price, trim};
use facts::{Builder, BuilderPlan, Every, Grant, Unit};

/// How often, as the end of a sentence: " a month", " a day", " once".
const fn every(e: Every) -> &'static str {
    match e {
        Every::Day => " a day",
        Every::Month => " a month",
        Every::Once => " to start",
    }
}

/// A count as people say it: "300,000", "1 million", "2.5 million".
fn count(n: f64) -> String {
    if n >= 1_000_000.0 {
        trim(n / 1_000_000.0) + " million"
    } else {
        grouped(n.round() as u64)
    }
}

/// One grant in words: "100 credits a month", "$5 to start", "1 million tokens a month", "7 messages a day".
pub fn grant(g: &Grant) -> String {
    let amount = match g.unit {
        Unit::Usd => money(g.amount) + " of use",
        Unit::Credits => count(g.amount) + if g.amount == 1.0 { " credit" } else { " credits" },
        Unit::Tokens => count(g.amount) + " tokens",
        Unit::Messages => count(g.amount) + if g.amount == 1.0 { " message" } else { " messages" },
    };
    amount + every(g.every)
}

/// What one unit costs on a paid plan: its price over what it gives each month, per credit or per million tokens.
/// Dollars of use need no rate, and a plan that gives no monthly credits or tokens has none.
pub fn rate(plan: &BuilderPlan) -> Option<(f64, Unit)> {
    if plan.monthly_usd <= 0.0 {
        return None;
    }
    plan.grants
        .iter()
        .find(|g| g.every == Every::Month && matches!(g.unit, Unit::Credits | Unit::Tokens))
        .map(|g| {
            let per = if g.unit == Unit::Tokens { 1_000_000.0 } else { 1.0 };
            (plan.monthly_usd * per / g.amount, g.unit)
        })
}

/// A rate in words: "$0.25 a credit", "$2.50 per million tokens".
pub fn rate_words((usd, unit): (f64, Unit)) -> String {
    price(usd)
        + match unit {
            Unit::Tokens => " per million tokens",
            _ => " a credit",
        }
}

/// The cheapest paid plan with a rate, and that rate: the yardstick for a free plan's grants.
pub fn yardstick(b: &Builder) -> Option<(&'static BuilderPlan, (f64, Unit))> {
    b.plans.0.iter().find_map(|p| rate(p).map(|r| (p, r)))
}

/// What a grant is worth in dollars at a rate, when it's counted in the same unit: 5 credits at $0.25 is $1.25.
pub fn worth(g: &Grant, (usd, unit): (f64, Unit)) -> Option<f64> {
    (g.unit == unit).then(|| {
        let per = if unit == Unit::Tokens { 1_000_000.0 } else { 1.0 };
        g.amount * usd / per
    })
}

/// A grant with its worth where it has one: "5 credits a day, worth $1.25 at Pro's price".
pub fn grant_with_worth(g: &Grant, yard: Option<(&BuilderPlan, (f64, Unit))>, own: &BuilderPlan) -> String {
    let words = grant(g);
    match yard {
        Some((p, r)) if !std::ptr::eq(p, own) => match worth(g, r) {
            Some(usd) => words + ", worth " + &money_small(usd) + " at " + p.name.0 + "’s price",
            None => words,
        },
        _ => words,
    }
}

/// Dollars, with cents only where they're needed and a small sum never rounded to nothing: "$1.25", "$0.75", "$25".
fn money_small(usd: f64) -> String {
    if usd < 1.0 { price(usd) } else { money(usd) }
}

/// The lowest monthly price of a paid plan, if there is one.
pub fn from_price(b: &Builder) -> Option<f64> {
    b.plans.iter().map(|p| p.monthly_usd).find(|v| *v > 0.0)
}

/// Whether a builder can be used without paying.
pub fn free(b: &Builder) -> bool {
    b.plans.iter().any(|p| p.monthly_usd == 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use facts::{BUILDERS, List, Text};

    fn plan(name: &'static str, usd: f64, grants: &'static [Grant]) -> BuilderPlan {
        BuilderPlan {
            name: Text(name),
            monthly_usd: usd,
            yearly_usd: None,
            per_seat: false,
            grants: List(grants),
            note: None,
        }
    }
    const fn g(amount: f64, unit: Unit, every: Every) -> Grant {
        Grant { amount, unit, every }
    }

    #[test]
    fn grants_read_as_people_say_them() {
        assert_eq!(grant(&g(100.0, Unit::Credits, Every::Month)), "100 credits a month");
        assert_eq!(grant(&g(1.0, Unit::Credits, Every::Day)), "1 credit a day");
        assert_eq!(grant(&g(5.0, Unit::Usd, Every::Once)), "$5 of use to start");
        assert_eq!(grant(&g(300_000.0, Unit::Tokens, Every::Day)), "300,000 tokens a day");
        assert_eq!(
            grant(&g(10_000_000.0, Unit::Tokens, Every::Month)),
            "10 million tokens a month"
        );
        assert_eq!(
            grant(&g(2_500_000.0, Unit::Tokens, Every::Month)),
            "2.5 million tokens a month"
        );
        assert_eq!(grant(&g(7.0, Unit::Messages, Every::Day)), "7 messages a day");
    }

    #[test]
    fn credits_and_tokens_turn_into_money() {
        const CREDITS: &[Grant] = &[g(100.0, Unit::Credits, Every::Month)];
        const TOKENS: &[Grant] = &[g(10_000_000.0, Unit::Tokens, Every::Month)];
        const DOLLARS: &[Grant] = &[g(20.0, Unit::Usd, Every::Month)];
        assert_eq!(
            rate(&plan("Pro", 25.0, CREDITS)).map(rate_words).as_deref(),
            Some("$0.25 a credit")
        );
        assert_eq!(
            rate(&plan("Pro", 25.0, TOKENS)).map(rate_words).as_deref(),
            Some("$2.50 per million tokens")
        );
        // Dollars of use are already money, and a free plan has no price to divide.
        assert_eq!(rate(&plan("Core", 20.0, DOLLARS)), None);
        assert_eq!(rate(&plan("Free", 0.0, CREDITS)), None);
    }

    #[test]
    fn a_free_grant_is_worth_what_the_paid_plan_charges() {
        const DAILY: &[Grant] = &[g(5.0, Unit::Credits, Every::Day)];
        const CREDITS: &[Grant] = &[g(100.0, Unit::Credits, Every::Month)];
        let (free, pro) = (plan("Free", 0.0, DAILY), plan("Pro", 25.0, CREDITS));
        let yard = rate(&pro).map(|r| (&pro, r));
        assert_eq!(
            grant_with_worth(&DAILY[0], yard, &free),
            "5 credits a day, worth $1.25 at Pro’s price"
        );
        // A paid plan isn't valued against itself, and other units can't be.
        assert_eq!(grant_with_worth(&CREDITS[0], yard, &pro), "100 credits a month");
        let messages = g(7.0, Unit::Messages, Every::Day);
        assert_eq!(grant_with_worth(&messages, yard, &free), "7 messages a day");
    }

    #[test]
    fn every_builder_says_what_it_costs() {
        for b in BUILDERS {
            assert!(free(b) || from_price(b).is_some(), "{} lists no price", b.name);
            for p in b.plans.iter().filter(|p| p.monthly_usd > 0.0) {
                let money = rate(p).is_some() || p.grants.iter().any(|g| g.unit == Unit::Usd);
                assert!(money, "{} {} gives nothing we can put in dollars", b.name, p.name);
            }
        }
    }
}
