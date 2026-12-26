//! Many small programs that each know almost nothing.

use crate::book::Ticket;
use crate::dice::Dice;
use crate::formula::Formula;

/// How a program forms its opinion.
#[derive(Clone, Copy, PartialEq)]
pub enum Mind {
    /// It trusts only its own hint.
    OwnHint,
    /// It starts from the price and adds its own hint.
    Listens,
    /// It listens, but all of them have read the same newspaper.
    SameHint,
}

/// The chance of a yes, in percent, after one hint. A hint is right
/// `sure` times in 100.
pub fn opinion(before: f64, hint_is_yes: bool, sure: f64) -> f64 {
    // Of 100 days like this one, `before` turn out yes and the rest no.
    // On how many of them would we see this hint?
    let (if_yes, if_no) = if hint_is_yes {
        (sure, 100.0 - sure)
    } else {
        (100.0 - sure, sure)
    };
    let yes_days = before * if_yes / 100.0;
    let no_days = (100.0 - before) * if_no / 100.0;
    100.0 * yes_days / (yes_days + no_days)
}

/// Buy the ticket that looks cheap, one at a time, until it no longer
/// does or the tokens are used up. The answer is what is left.
pub fn trade(formula: &mut Formula, opinion: f64, mut tokens: f64) -> f64 {
    let (ticket, worth) = if opinion > formula.yes_price() {
        (Ticket::Yes, opinion)
    } else {
        (Ticket::No, 100.0 - opinion)
    };
    loop {
        let mut after = formula.clone();
        let cost = after.sell(ticket, 1.0);
        if cost > worth || cost > tokens {
            return tokens;
        }
        tokens -= cost;
        *formula = after;
    }
}

/// One question. The answer is how likely the market says the true answer
/// is, in percent, and whether a count of all the hints is right.
pub fn question(
    dice: &mut Dice,
    programs: i64,
    mind: Mind,
    tokens: f64,
) -> (f64, bool) {
    let answer = dice.chance(50);
    let mut formula = Formula::new(100.0);
    let mut yes_hints = 0;
    let mut hint = answer;
    for number in 0..programs {
        if number == 0 || mind != Mind::SameHint {
            hint = if dice.chance(55) { answer } else { !answer };
        }
        yes_hints += hint as i64;
        let before = match mind {
            Mind::OwnHint => 50.0,
            Mind::Listens | Mind::SameHint => formula.yes_price(),
        };
        trade(&mut formula, opinion(before, hint, 55.0), tokens);
    }
    let count_says = 2 * yes_hints > programs;
    let price = formula.yes_price();
    let on_answer = if answer { price } else { 100.0 - price };
    (on_answer, count_says == answer)
}

/// A thousand questions for each size of the crowd.
pub fn run(mind: Mind, tokens: f64) -> String {
    let mut table = String::from(
        "programs  market right  how sure it was  counting is right",
    );
    for programs in [1, 11, 101, 1001] {
        let mut dice = Dice(8);
        let (mut market, mut sure, mut count) = (0, 0.0, 0);
        for _ in 0..1000 {
            let (price, c) = question(&mut dice, programs, mind, tokens);
            market += (price > 50.0) as i64;
            sure += price.max(100.0 - price) / 1000.0;
            count += c as i64;
        }
        let (m, c) = (market as f64 / 10.0, count as f64 / 10.0);
        table += &format!("\n{programs:>8}{m:>13.1}%{sure:>16.1}%{c:>18.1}%");
    }
    table
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hint_moves_the_opinion_a_little() {
        assert!((opinion(50.0, true, 55.0) - 55.0).abs() < 1e-9);
        assert!((opinion(60.0, true, 55.0) - 64.7).abs() < 0.05);
        assert!((opinion(60.0, false, 55.0) - 55.1).abs() < 0.05);
    }

    #[test]
    fn a_program_stops_at_its_opinion() {
        let mut formula = Formula::new(100.0);
        trade(&mut formula, 60.0, 1e9);
        assert!((formula.yes_price() - 60.0).abs() < 0.5);
        let left = trade(&mut formula, 99.0, 100.0);
        assert!((0.0..100.0).contains(&left));
    }
}
