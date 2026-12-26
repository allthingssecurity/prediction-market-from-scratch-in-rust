use chaupal::book::{Order, Trade, Wants};
use chaupal::market::Market;
use chaupal::words::read_order;

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(|w| w.as_str()).collect();
    match words.as_slice() {
        ["sunday", "rain"] => sunday(true),
        ["sunday", "dry"] => sunday(false),
        ["orders", orders @ ..] => play_orders(orders),
        _ => println!(
            "chaupal, a small market for forecasts. Try: chaupal sunday rain"
        ),
    }
}

/// Meera makes a pair of tickets, you buy the Yes for 45, and then Sunday comes.
fn sunday(rain: bool) {
    let mut market = Market::default();
    let meera = market.find("Meera");
    market.find("you");

    market.split(meera, 1).expect("Meera has 1000 tokens");
    market.show("Meera makes a pair:");
    for text in ["Meera sells 1 Yes at 45", "you buy 1 Yes at 45"] {
        market.order(read_order(text).expect("a good order"));
    }
    market.show("You buy the Yes for 45:");
    market.settle(rain);
    market.show(if rain { "It rains:" } else { "It stays dry:" });
}

/// Place the orders one after another and say what happens.
fn play_orders(orders: &[&str]) {
    let mut market = Market::default();
    for text in orders {
        println!("{text}");
        match read_order(text) {
            Ok(order) => {
                for trade in market.order(order) {
                    println!("  {}", tell(&trade));
                }
            }
            Err(why) => println!("  no: {why}"),
        }
    }
    show_waiting(&market);
    market.show("At the end:");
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

/// The waiting orders, each with its price told as the price of a Yes.
fn show_waiting(market: &Market) {
    let line = |o: &Order| {
        let verb = if o.wants == Wants::Buy {
            if o.who == "you" { "buy" } else { "buys" }
        } else {
            if o.who == "you" { "sell" } else { "sells" }
        };
        let what = format!("{verb} {} {:?} at {}", o.count, o.ticket, o.price);
        println!("{:>8}  {} {what}", o.yes_price(), o.who);
    };
    println!("Waiting, hoping for no:");
    market.book.no_side.iter().rev().for_each(line);
    println!("Waiting, hoping for yes:");
    market.book.yes_side.iter().for_each(line);
}
