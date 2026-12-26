use chaupal::book::Book;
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
    let you = market.join("you", 1000);
    let meera = market.join("Meera", 1000);

    market.split(meera, 1).expect("Meera has 1000 tokens");
    market.show("Meera makes a pair:");
    market.sell_yes(meera, you, 45);
    market.show("You buy the Yes for 45:");
    market.settle(rain);
    market.show(if rain { "It rains:" } else { "It stays dry:" });
}

/// Place the orders one after another and say what happens.
fn play_orders(orders: &[&str]) {
    let mut book = Book::default();
    for text in orders {
        println!("{text}");
        match read_order(text) {
            Ok(order) => {
                for t in book.place(order) {
                    println!(
                        "  trade: {} from {} to {} for {}",
                        t.count, t.seller, t.buyer, t.price
                    );
                }
            }
            Err(why) => println!("  no: {why}"),
        }
    }
    println!("At the end:");
    book.show();
}
