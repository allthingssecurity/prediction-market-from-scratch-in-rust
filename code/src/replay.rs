//! Give the formula the trades that researchers made in 2015.

use crate::book::Ticket;
use crate::formula::Formula;

const TRADES: &str = include_str!("../data/trades.txt");

/// Repeat every trade, and compare the prices and the payments.
pub fn run() -> String {
    let mut formula = Formula::new(100.0);
    let (mut market, mut markets, mut trades, mut paid) = ("", 0, 0, 0);
    let (mut worst_price, mut worst_cost) = (0f64, 0f64);
    for line in TRADES.lines().filter(|l| !l.starts_with('#')) {
        let words: Vec<&str> = line.split(' ').collect();
        if words[0] != market {
            market = words[0];
            markets += 1;
            formula = Formula::new(100.0);
        }
        let ticket = if words[1] == "Yes" {
            Ticket::Yes
        } else {
            Ticket::No
        };
        let number = |text: &str| text.parse::<f64>().expect("a number");
        let cost = formula.sell(ticket, number(words[2]));
        let price_gap = (formula.yes_price() - number(words[3])).abs();
        worst_price = worst_price.max(price_gap);
        trades += 1;
        if words[4] != "-" {
            worst_cost = worst_cost.max((cost - number(words[4])).abs());
            paid += 1;
        }
    }
    format!(
        "{markets} markets\n\
         {trades} prices, largest difference {worst_price:.4}\n\
         {paid} payments, largest difference {worst_cost:.4}"
    )
}
