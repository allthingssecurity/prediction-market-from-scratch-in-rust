use chaupal::book::{Order, Trade, Wants};
use chaupal::market::Market;
use chaupal::shake;
use chaupal::words::{number, read_order};

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(|w| w.as_str()).collect();
    match words.as_slice() {
        ["sunday", "rain"] => sunday(true),
        ["sunday", "dry"] => sunday(false),
        ["shake", steps] => shake(steps),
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
        let order = read_order(text).expect("a good order");
        market.order(order).expect("they have enough");
    }
    market.show("You buy the Yes for 45:");
    market.settle(rain);
    market.show(if rain { "It rains:" } else { "It stays dry:" });
}

/// Let five people do random things, and count everything after each one.
fn shake(steps: &str) {
    match number(steps, 1, 100_000_000).and_then(shake::run) {
        Ok(done) => println!("{done}\nnothing lost, nothing made"),
        Err(why) => println!("{why}"),
    }
}

/// Place the orders one after another and say what happens.
fn play_orders(orders: &[&str]) {
    let mut market = Market::default();
    for text in orders {
        println!("{text}");
        match play(&mut market, text) {
            Ok(trades) => {
                for trade in trades {
                    println!("  {}", tell(&trade));
                }
            }
            Err(why) => println!("  no: {why}"),
        }
    }
    show_waiting(&market);
    market.show("At the end:");
}

/// One line: a new order, or "you cancel 3".
fn play(market: &mut Market, text: &str) -> Result<Vec<Trade>, String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    if let [name, "cancel" | "cancels", number] = words.as_slice() {
        let number = number.parse().map_err(|_| "which order?".to_string())?;
        market.cancel(name, number)?;
        return Ok(Vec::new());
    }
    market.order(read_order(text)?)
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
        println!(
            "{:>8}  {} {what} (order {})",
            o.yes_price(),
            o.who,
            o.number
        );
    };
    println!("Waiting, hoping for no:");
    market.book.no_side.iter().rev().for_each(line);
    println!("Waiting, hoping for yes:");
    market.book.yes_side.iter().for_each(line);
}
