//! Three ways to cheat, tried out in our own market.

use crate::crowd::{opinion, trade};
use crate::dice::Dice;
use crate::formula::Formula;
use crate::market::Market;
use crate::words::read_order;

/// One person with two accounts sells the same ten tickets back and forth.
pub fn with_yourself(rounds: i64, fee: i64) -> Result<String, String> {
    let mut market = Market::default();
    let left = market.join("left", 3_000);
    let right = market.join("right", 3_000);
    let house = market.join("house", 0);
    market.split(left, 10)?;
    let mut traded = 0;
    for round in 0..rounds {
        let (seller, buyer, taker) = if round % 2 == 0 {
            ("left", "right", right)
        } else {
            ("right", "left", left)
        };
        market.order(read_order(&format!("{seller} sells 10 Yes at 80"))?)?;
        for t in
            market.order(read_order(&format!("{buyer} buys 10 Yes at 80"))?)?
        {
            traded += t.count;
        }
        if market.people[taker].tokens < 10 * fee {
            return Err("the fees have eaten everything".to_string());
        }
        market.people[taker].tokens -= 10 * fee;
        market.people[house].tokens += 10 * fee;
    }
    market.check()?;
    market.settle(true);
    let both = market.people[left].tokens + market.people[right].tokens;
    Ok(format!(
        "{traded} tickets traded, last price 80\n\
         before: 6000 tokens, after: {both}"
    ))
}

/// How often the push is repeated, to get an average.
const RUNS: u64 = 1000;

/// A question whose true chance is 30%. Somebody buys Yes to make it look
/// likely, and then more visitors come.
pub fn push(tokens: f64) -> String {
    let mut table =
        String::from("price of a Yes       others know better   others listen");
    let mut columns = Vec::new();
    for listens in [false, true] {
        let mut sums = vec![0.0; 6];
        for run in 1..=RUNS {
            let one = push_once(tokens, listens, Dice(run));
            for (sum, value) in sums.iter_mut().zip(one) {
                *sum += value / RUNS as f64;
            }
        }
        columns.push(sums);
    }
    let rows = [
        "before",
        "after the push",
        "1 visitor later",
        "5 visitors",
        "50 visitors",
    ];
    for (i, row) in rows.iter().enumerate() {
        let (a, b) = (columns[0][i], columns[1][i]);
        table += &format!("\n{row:<18}{a:>14.1}{b:>18.1}");
    }
    table + &format!("\nthe push costs {:.0} tokens on average", -columns[0][5])
}

/// The prices along the way, and at the end what the pusher can expect.
fn push_once(tokens: f64, listens: bool, mut dice: Dice) -> Vec<f64> {
    let mut formula = Formula::new(100.0);
    visitors(&mut formula, &mut dice, 100, false);
    let mut column = vec![formula.yes_price()];
    let before = formula.yes;
    let left = trade(&mut formula, 95.0, tokens);
    let expected = 30.0 * (formula.yes - before) - (tokens - left);
    column.push(formula.yes_price());
    for more in [1, 4, 45] {
        visitors(&mut formula, &mut dice, more, listens);
        column.push(formula.yes_price());
    }
    column.push(expected);
    column
}

/// Visitors with 1000 tokens each. Some have looked into the question
/// themselves, and miss the truth by up to 15. The others believe the price
/// and add a small hint.
fn visitors(formula: &mut Formula, dice: &mut Dice, count: i64, listens: bool) {
    for _ in 0..count {
        let thinks = if listens {
            opinion(formula.yes_price(), dice.chance(45), 55.0)
        } else {
            (30 + dice.from_to(-15, 15)) as f64
        };
        trade(formula, thinks, 1000.0);
    }
}

/// Somebody already knows that the answer is yes.
pub fn early(tokens: f64) -> String {
    let mut formula = Formula::new(100.0);
    trade(&mut formula, 60.0, 1e9);
    let before = (formula.yes, formula.yes_price());
    let left = trade(&mut formula, 99.0, tokens);
    let tickets = formula.yes - before.0;
    let after = formula.yes_price();
    format!(
        "{tickets} Yes for {:.0} tokens, the price goes from {:.0} to {after:.0}\n\
         they pay {:.0}: {:.0} tokens won",
        tokens - left,
        before.1,
        100.0 * tickets,
        100.0 * tickets - (tokens - left)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trading_with_yourself_costs_only_the_fee() {
        assert!(with_yourself(100, 0).unwrap().ends_with("after: 6000"));
        assert!(with_yourself(100, 1).unwrap().ends_with("after: 5000"));
        assert!(with_yourself(1000, 1).is_err());
    }
}
