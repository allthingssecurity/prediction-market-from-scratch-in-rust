//! Shake the market hard and look whether a token falls out.

use crate::book::{Order, Ticket, Wants};
use crate::dice::Dice;
use crate::market::Market;

/// Random splits, merges, orders and cancellations, checked one by one.
pub fn run(steps: i64) -> Result<String, String> {
    let mut dice = Dice(1);
    let mut market = Market::default();
    for name in ["ann", "ben", "cat", "dan", "eve"] {
        market.join(name, 10_000);
    }
    let (mut done, mut refused, mut trades) = (0, 0, 0);
    for step in 1..=steps {
        let who = dice.from_to(0, 4) as usize;
        let name = market.people[who].name.clone();
        let count = dice.from_to(1, 20);
        let result = match dice.from_to(1, 10) {
            1 => market.split(who, count),
            2 => market.merge(who, count),
            3..=5 => {
                let waiting = market.book.waiting().count() as i64;
                let pick = dice.from_to(0, waiting.max(1) - 1) as usize;
                let waiting = market.book.waiting().nth(pick);
                match waiting.map(|o| (o.who.clone(), o.number)) {
                    Some((name, number)) => market.cancel(&name, number),
                    None => Err("nothing is waiting".to_string()),
                }
            }
            6 | 7 => {
                let ticket = if dice.chance(50) {
                    Ticket::Yes
                } else {
                    Ticket::No
                };
                let count = if dice.chance(50) { count } else { -count };
                market.take(&name, ticket, count).map(|_| ())
            }
            _ => {
                let order = Order {
                    number: 0,
                    who: name,
                    wants: if dice.chance(50) {
                        Wants::Buy
                    } else {
                        Wants::Sell
                    },
                    ticket: if dice.chance(50) {
                        Ticket::Yes
                    } else {
                        Ticket::No
                    },
                    count,
                    price: dice.from_to(1, 99),
                };
                market.order(order).map(|t| trades += t.len())
            }
        };
        match result {
            Ok(()) => done += 1,
            Err(_) => refused += 1,
        }
        market
            .check()
            .map_err(|why| format!("after step {step}: {why}"))?;
    }
    market.settle(true);
    market.check()?;
    if market.jar != 0 {
        return Err("the jar is not empty".to_string());
    }
    Ok(format!("{done} done, {refused} refused, {trades} trades"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn nothing_falls_out() {
        super::run(20_000).unwrap();
    }
}
