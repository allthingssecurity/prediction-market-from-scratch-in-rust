//! The list of open orders, and the rule that brings two of them together.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wants {
    Buy,
    Sell,
}

/// "Meera sells 3 at 60."
#[derive(Clone, PartialEq, Debug)]
pub struct Order {
    pub who: String,
    pub wants: Wants,
    pub count: i64,
    pub price: i64,
}

/// Two orders have met.
#[derive(PartialEq, Debug)]
pub struct Trade {
    pub buyer: String,
    pub seller: String,
    pub count: i64,
    pub price: i64,
}

/// The orders that are still waiting. The best one is first in each list.
#[derive(Default)]
pub struct Book {
    pub buys: Vec<Order>,
    pub sells: Vec<Order>,
}

impl Book {
    /// A new order arrives. It trades with whoever fits, and the rest waits.
    pub fn place(&mut self, mut new: Order) -> Vec<Trade> {
        let mut trades = Vec::new();
        while new.count > 0 {
            let others = match new.wants {
                Wants::Buy => &mut self.sells,
                Wants::Sell => &mut self.buys,
            };
            let Some(best) = others.first_mut() else {
                break;
            };
            let fits = match new.wants {
                Wants::Buy => best.price <= new.price,
                Wants::Sell => best.price >= new.price,
            };
            if !fits {
                break;
            }
            let count = new.count.min(best.count);
            let (buyer, seller) = match new.wants {
                Wants::Buy => (new.who.clone(), best.who.clone()),
                Wants::Sell => (best.who.clone(), new.who.clone()),
            };
            trades.push(Trade {
                buyer,
                seller,
                count,
                price: best.price,
            });
            new.count -= count;
            best.count -= count;
            if best.count == 0 {
                others.remove(0);
            }
        }
        if new.count > 0 {
            self.wait(new);
        }
        trades
    }

    /// Put an order in its place: behind all that are better or equal.
    fn wait(&mut self, new: Order) {
        let list = match new.wants {
            Wants::Buy => &mut self.buys,
            Wants::Sell => &mut self.sells,
        };
        let place = list.iter().position(|old| match new.wants {
            Wants::Buy => new.price > old.price,
            Wants::Sell => new.price < old.price,
        });
        list.insert(place.unwrap_or(list.len()), new);
    }

    /// Print the waiting orders, the dearest offer on top.
    pub fn show(&self) {
        println!("  waiting to sell:");
        for order in self.sells.iter().rev() {
            println!("{:>8}  {} x {}", order.price, order.count, order.who);
        }
        println!("  waiting to buy:");
        for order in &self.buys {
            println!("{:>8}  {} x {}", order.price, order.count, order.who);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::words::read_order;

    fn play(orders: &[&str]) -> (Book, Vec<Trade>) {
        let mut book = Book::default();
        let mut trades = Vec::new();
        for text in orders {
            trades.extend(book.place(read_order(text).unwrap()));
        }
        (book, trades)
    }

    #[test]
    fn the_best_price_comes_first_and_then_the_earlier_order() {
        let (_, trades) = play(&[
            "Ann sells 1 at 62",
            "Bob sells 1 at 60",
            "Cat sells 1 at 60",
            "you buy 3 at 65",
        ]);
        let sellers: Vec<&str> =
            trades.iter().map(|t| t.seller.as_str()).collect();
        assert_eq!(sellers, ["Bob", "Cat", "Ann"]);
        assert_eq!(trades[0].price, 60);
    }

    #[test]
    fn the_rest_of_an_order_waits() {
        let (book, trades) = play(&["Ann sells 1 at 60", "you buy 3 at 60"]);
        assert_eq!(trades.len(), 1);
        assert_eq!((book.buys[0].count, book.sells.len()), (2, 0));
    }
}
