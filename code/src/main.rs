use chaupal::book::{Order, Ticket, Trade, Wants};
use chaupal::formula::Formula;
use chaupal::market::Market;
use chaupal::shake;
use chaupal::words::{number, read_order, read_ticket};

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(|w| w.as_str()).collect();
    match words.as_slice() {
        ["sunday", "rain"] => sunday(true),
        ["sunday", "dry"] => sunday(false),
        ["price", tickets] => price(tickets),
        ["replay"] => println!("{}", chaupal::replay::run()),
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

/// One line: a new order, "you cancel 3", "you take 10 Yes" from the
/// formula, or "you return 10 Yes" to it.
fn play(market: &mut Market, text: &str) -> Result<Vec<Trade>, String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    if let [name, "cancel" | "cancels", number] = words.as_slice() {
        let number = number.parse().map_err(|_| "which order?".to_string())?;
        market.cancel(name, number)?;
        return Ok(Vec::new());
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
        println!("  {verb} {}, and Yes now costs {price:.1}", tokens.abs());
        return Ok(Vec::new());
    }
    market.order(read_order(text)?)
}

/// The formula's price after so many Yes, and what it stands to lose.
fn price(tickets: &str) {
    println!("Yes sold   price   got    must pay  loses, if the answer is yes");
    let steps: Vec<&str> = tickets.split(',').collect();
    for step in steps {
        let Ok(count) = number(step, 0, 5_000) else {
            continue;
        };
        let mut formula = Formula::new(100.0);
        let got = formula.sell(Ticket::Yes, count as f64);
        let (price, pays) = (formula.yes_price(), 100 * count);
        let loss = pays as f64 - got;
        println!("{count:>8}{price:>8.1}{got:>8.0}{pays:>10}{loss:>8.0}");
    }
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
