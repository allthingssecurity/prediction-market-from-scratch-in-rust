//! What people can say to the market, one line at a time.

use crate::book::{Trade, Wants};
use crate::market::Market;
use crate::words::{number, read_order, read_ticket};

/// One line: a new order, "you cancel 3", "you take 10 Yes" from the
/// formula, or "you return 10 Yes" to it.
pub fn play(market: &mut Market, text: &str) -> Result<Vec<String>, String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    if let [name, "cancel" | "cancels", number] = words.as_slice() {
        let number = number.parse().map_err(|_| "which order?".to_string())?;
        market.cancel(name, number)?;
        return Ok(vec!["taken back".to_string()]);
    }
    if let [
        name,
        verb @ ("take" | "takes" | "return" | "returns"),
        count,
        ticket,
    ] = words.as_slice()
    {
        let count = number(count, 1, 1_000)?;
        let ticket = read_ticket(ticket)?;
        let sign = if verb.starts_with("take") { 1 } else { -1 };
        let tokens = market.take(name, ticket, sign * count)?;
        let price = market.formula.as_ref().map_or(0.0, |f| f.yes_price());
        let verb = if tokens < 0 { "got" } else { "paid" };
        let told =
            format!("{verb} {}, and Yes now costs {price:.1}", tokens.abs());
        return Ok(vec![told]);
    }
    let trades = market.order(read_order(text)?)?;
    Ok(trades.iter().map(tell).collect())
}

/// A trade in words.
fn tell(t: &Trade) -> String {
    let (yes, no) = (&t.yes_side, &t.no_side);
    let (n, p, q) = (t.count, t.yes_price, 100 - t.yes_price);
    match (yes.wants, no.wants) {
        (Wants::Buy, Wants::Buy) => {
            let (a, b) = (&yes.who, &no.who);
            format!("{n} new: Yes to {a} for {p}, No to {b} for {q}")
        }
        (Wants::Sell, Wants::Sell) => {
            let (a, b) = (&yes.who, &no.who);
            format!("{n} given back: Yes by {b} for {p}, No by {a} for {q}")
        }
        (Wants::Buy, Wants::Sell) => {
            format!("{n} Yes from {} to {} for {p}", no.who, yes.who)
        }
        (Wants::Sell, Wants::Buy) => {
            format!("{n} No from {} to {} for {q}", yes.who, no.who)
        }
    }
}
