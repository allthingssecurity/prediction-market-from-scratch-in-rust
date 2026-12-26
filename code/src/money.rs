//! Who makes money, and who loses it?

use crate::book::{Order, Ticket, Wants};
use crate::dice::Dice;
use crate::formula::FORMULA;
use crate::market::Market;

/// The kinds of traders, and how many there are of each.
const CAST: [(&str, i64); 4] = [
    ("knower", 1),
    ("guesser", 10),
    ("shop", 1),
    ("gapfinder", 1),
];

/// The formula of this market is livelier than the one before: four
/// tickets move its price from 50 to more than 53.
const CALM: f64 = 30.0;

/// Where somebody looks before buying.
#[derive(Clone, Copy, PartialEq)]
enum Looks {
    OnlyAtFormula,
    OnlyAtOrders,
    Everywhere,
}

/// The cheapest offer for one ticket: the price, and whether it comes from
/// a waiting order.
fn cheapest(
    market: &Market,
    ticket: Ticket,
    looks: Looks,
) -> Option<(i64, bool)> {
    let mut formula = market.formula.clone().expect("it is open");
    let from_formula = (formula.sell(ticket, 1.0).ceil() as i64, false);
    let waiting = match ticket {
        Ticket::Yes => market.book.no_side.first().map(|o| o.yes_price()),
        Ticket::No => market.book.yes_side.first().map(|o| 100 - o.yes_price()),
    };
    let from_order = waiting.map(|price| (price, true));
    match (looks, from_order) {
        (Looks::OnlyAtOrders, order) => order,
        (Looks::Everywhere, Some(order)) if order.0 <= from_formula.0 => {
            Some(order)
        }
        _ => Some(from_formula),
    }
}

/// Buy one ticket at the offer that was found.
fn buy(
    market: &mut Market,
    name: &str,
    ticket: Ticket,
    (price, waiting): (i64, bool),
    fee: i64,
) -> Result<(), String> {
    let who = market.find(name);
    if market.people[who].tokens < price + fee {
        return Err("not enough tokens".to_string());
    }
    if waiting {
        market.order(buying(name, ticket, price))?;
    } else {
        market.take(name, ticket, 1)?;
    }
    let house = market.find("house");
    market.people[who].tokens -= fee;
    market.people[house].tokens += fee;
    Ok(())
}

fn buying(name: &str, ticket: Ticket, price: i64) -> Order {
    Order {
        number: 0,
        who: name.to_string(),
        wants: Wants::Buy,
        ticket,
        count: 1,
        price,
    }
}

/// Somebody with an opinion buys up to five tickets that look cheap.
fn trade(
    market: &mut Market,
    name: &str,
    opinion: i64,
    looks: Looks,
    fee: i64,
) {
    for _ in 0..5 {
        let mut best = None;
        for (ticket, worth) in
            [(Ticket::Yes, opinion), (Ticket::No, 100 - opinion)]
        {
            let Some(offer) = cheapest(market, ticket, looks) else {
                continue;
            };
            let gain = worth - offer.0 - fee;
            if gain > 0 && best.is_none_or(|(other, _, _)| gain > other) {
                best = Some((gain, ticket, offer));
            }
        }
        let Some((_, ticket, offer)) = best else {
            return;
        };
        if buy(market, name, ticket, offer, fee).is_err() {
            return;
        }
    }
}

/// A Yes in one place and a No in another, together for less than 100.
fn find_gaps(market: &mut Market, fee: i64) {
    let everywhere = Looks::Everywhere;
    while let (Some(yes), Some(no)) = (
        cheapest(market, Ticket::Yes, everywhere),
        cheapest(market, Ticket::No, everywhere),
    ) {
        if yes.0 + no.0 + 2 * fee >= 100
            || buy(market, "gapfinder", Ticket::Yes, yes, fee).is_err()
            || buy(market, "gapfinder", Ticket::No, no, fee).is_err()
        {
            return;
        }
    }
}

/// The shop takes back its old orders and offers both tickets again, each
/// a little cheaper than the formula's price.
fn keep_shop(market: &mut Market, margin: i64) {
    let old: Vec<u64> = market
        .book
        .waiting()
        .filter(|o| o.who == "shop")
        .map(|o| o.number)
        .collect();
    for number in old {
        market.cancel("shop", number).expect("it was waiting");
    }
    let formula = market.formula.as_ref().expect("it is open");
    let middle = formula.yes_price().round() as i64;
    for (ticket, price) in [
        (Ticket::Yes, middle - margin),
        (Ticket::No, 100 - middle - margin),
    ] {
        if (1..=99).contains(&price) {
            for _ in 0..5 {
                let _ = market.order(buying("shop", ticket, price));
            }
        }
    }
}

/// Somebody comes first and moves the price to what everybody knows.
fn open_near(market: &mut Market, price: i64) {
    market.join("early", 100_000);
    let price = price.clamp(3, 97) as f64;
    let lead = CALM * (price / (100.0 - price)).ln();
    let ticket = if lead > 0.0 { Ticket::Yes } else { Ticket::No };
    let count = lead.abs().round() as i64;
    market.take("early", ticket, count).expect("early is rich");
}

/// Play one question, and add up what everybody has won or lost.
fn question(dice: &mut Dice, fee: i64, won: &mut [i64]) {
    let mut market = Market::default();
    market.open_formula(CALM);
    market.join("house", 0);
    let chance = dice.from_to(5, 95);
    open_near(&mut market, chance + dice.from_to(-10, 10));
    let mut names = Vec::new();
    let mut opinions = Vec::new();
    for (kind, count) in CAST {
        for number in 0..count {
            let name = if count > 1 {
                format!("{kind}{number}")
            } else {
                kind.into()
            };
            market.join(&name, 1000);
            names.push(name);
            let mistake = if kind == "guesser" {
                dice.from_to(-30, 30)
            } else {
                0
            };
            opinions.push((chance + mistake).clamp(2, 98));
        }
    }
    for _ in 0..100 {
        let who = dice.from_to(0, names.len() as i64 - 1) as usize;
        match names[who].as_str() {
            "shop" => keep_shop(&mut market, 3),
            "gapfinder" => find_gaps(&mut market, fee),
            "knower" => {
                trade(&mut market, "knower", chance, Looks::Everywhere, fee)
            }
            // Half of the guessers know only one place, half the other.
            name => {
                let looks = if who.is_multiple_of(2) {
                    Looks::OnlyAtFormula
                } else {
                    Looks::OnlyAtOrders
                };
                trade(&mut market, name, opinions[who], looks, fee)
            }
        }
    }
    market.settle(dice.chance(chance));
    market.check().expect("no token is lost");
    let worst = (100.0 * CALM * 2f64.ln()).ceil() as i64;
    for person in &market.people {
        let kind = CAST.iter().position(|(k, _)| person.name.starts_with(k));
        let (row, start) = match (kind, person.name.as_str()) {
            (Some(row), _) => (row, 1000),
            (None, FORMULA) => (CAST.len(), worst),
            (None, "early") => (CAST.len() + 1, 100_000),
            _ => (CAST.len() + 2, 0),
        };
        won[row] += person.tokens - start;
    }
}

/// Play many questions. The answer is the average for each kind.
pub fn run(fee: i64, questions: i64) -> String {
    let mut dice = Dice(9);
    let mut won = vec![0i64; CAST.len() + 3];
    for _ in 0..questions {
        question(&mut dice, fee, &mut won);
    }
    let names = [
        "knower",
        "10 guessers",
        "shop",
        "gapfinder",
        "formula",
        "early",
        "house",
    ];
    let mut table = String::from("tokens won or lost per question");
    for (name, sum) in names.iter().zip(&won) {
        table +=
            &format!("\n{name:<14}{:>+8.1}", *sum as f64 / questions as f64);
    }
    let all: i64 = won.iter().sum();
    table + &format!("\n{:<14}{:>8.1}", "all together", all as f64)
}

#[cfg(test)]
mod tests {
    #[test]
    fn what_one_wins_the_others_lose() {
        for fee in [0, 2] {
            assert!(super::run(fee, 50).ends_with("     0.0"));
        }
    }
}
