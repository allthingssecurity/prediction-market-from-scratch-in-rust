//! Reading an order from a line of text.

use crate::book::{Order, Ticket, Wants};

/// "Meera sells 3 Yes at 60" becomes an order.
pub fn read_order(text: &str) -> Result<Order, String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let [who, verb, count, ticket, "at", price] = words.as_slice() else {
        return Err("write it like this: Meera sells 3 Yes at 60".to_string());
    };
    let wants = match *verb {
        "buy" | "buys" => Wants::Buy,
        "sell" | "sells" => Wants::Sell,
        _ => return Err(format!("buy or sell? ({text})")),
    };
    let ticket = read_ticket(ticket)?;
    Ok(Order {
        number: 0,
        who: who.to_string(),
        wants,
        ticket,
        count: number(count, 1, 1_000)?,
        price: number(price, 1, 99)?,
    })
}

pub fn read_ticket(text: &str) -> Result<Ticket, String> {
    match text {
        "Yes" | "yes" => Ok(Ticket::Yes),
        "No" | "no" => Ok(Ticket::No),
        _ => Err(format!("Yes or No? ({text})")),
    }
}

/// A whole number between two limits.
pub fn number(text: &str, low: i64, high: i64) -> Result<i64, String> {
    match text.parse() {
        Ok(n) if (low..=high).contains(&n) => Ok(n),
        _ => Err(format!("{text} is not a number from {low} to {high}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nonsense_is_refused() {
        assert!(read_order("Meera sells 3 Yes at 60").is_ok());
        for text in [
            "",
            "Meera sells",
            "Meera sells 3 Yes at 100",
            "x eats 1 No at 5",
        ] {
            assert!(read_order(text).is_err(), "{text}");
        }
    }
}
