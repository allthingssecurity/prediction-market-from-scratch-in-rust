use chaupal::book::{Order, Ticket, Wants};
use chaupal::chain;
use chaupal::cheat;
use chaupal::crowd::{self, Mind};
use chaupal::fingerprint::fingerprint;
use chaupal::formula::Formula;
use chaupal::market::Market;
use chaupal::money;
use chaupal::play::play;
use chaupal::score;
use chaupal::serve;
use chaupal::shake;
use chaupal::verdict::{self, Verdict};
use chaupal::words::{number, read_order};

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(|w| w.as_str()).collect();
    match words.as_slice() {
        ["sunday", "rain"] => sunday(true),
        ["sunday", "dry"] => sunday(false),
        ["price", tickets] => price(tickets),
        ["crowd", mind @ ("own" | "listens" | "same"), tokens] => {
            let mind = match *mind {
                "own" => Mind::OwnHint,
                "listens" => Mind::Listens,
                _ => Mind::SameHint,
            };
            match number(tokens, 1, 1_000_000_000) {
                Ok(tokens) => println!("{}", crowd::run(mind, tokens as f64)),
                Err(why) => println!("{why}"),
            }
        }
        ["money", fee] => match number(fee, 0, 20) {
            Ok(fee) => println!("{}", money::run(fee, 10_000)),
            Err(why) => println!("{why}"),
        },
        ["cheat", "self", fee] => {
            let fee = number(fee, 0, 20);
            match fee.and_then(|fee| cheat::with_yourself(100, fee)) {
                Ok(told) | Err(told) => println!("{told}"),
            }
        }
        ["cheat", way @ ("push" | "early"), tokens] => {
            match number(tokens, 1, 1_000_000) {
                Ok(t) if *way == "push" => {
                    println!("{}", cheat::push(t as f64))
                }
                Ok(t) => println!("{}", cheat::early(t as f64)),
                Err(why) => println!("{why}"),
            }
        }
        ["verdict", lines @ ..] => settle_it(lines),
        ["score"] => println!("{}", score::compare()),
        ["score", "groups"] => println!("{}", score::groups()),
        ["score", "luck"] => println!("{}", score::luck(1_000_000)),
        ["chain"] => show_chain(),
        ["chain", "five"] => println!("{}", chain::five_computers()),
        ["fingerprint", text] => println!("{}", fingerprint(text)),
        ["replay"] => println!("{}", chaupal::replay::run()),
        ["serve", question] => serve::run(question, "127.0.0.1"),
        ["serve", question, "wifi"] => serve::run(question, "0.0.0.0"),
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
            Ok(lines) => lines.iter().for_each(|l| println!("  {l}")),
            Err(why) => println!("  no: {why}"),
        }
    }
    show_waiting(&market);
    market.show("At the end:");
}

/// You have ten Yes, Meera has ten No, and now somebody says what happened.
fn settle_it(lines: &[&str]) {
    let mut market = Market::default();
    for line in ["you buy 10 Yes at 60", "Meera buys 10 No at 40"] {
        play(&mut market, line).expect("they have enough");
    }
    let mut verdict = Verdict::default();
    for line in lines {
        println!("{line}");
        if let Err(why) = verdict::say(&mut verdict, &mut market, line) {
            println!("  no: {why}");
        }
    }
    println!("{:?}", verdict.step);
    market.show("At the end:");
}

/// The pages of the example, and the market that comes out of them.
fn show_chain() {
    let chain = chain::example();
    for (number, page) in chain.pages.iter().enumerate() {
        println!("page {}, after {:.12}", number + 1, page.before);
        page.lines.iter().for_each(|line| println!("  {line}"));
        println!("  fingerprint {:.12}", page.fingerprint());
    }
    chain.replay().show("What comes out:");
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
