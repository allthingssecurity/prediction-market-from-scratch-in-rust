//! The list of open orders, and the rule that brings two of them together.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wants {
    Buy,
    Sell,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ticket {
    Yes,
    No,
}

/// "Meera sells 3 Yes at 60."
#[derive(Clone, PartialEq, Debug)]
pub struct Order {
    /// The market gives every order a number, so that it can be cancelled.
    pub number: u64,
    pub who: String,
    pub wants: Wants,
    pub ticket: Ticket,
    pub count: i64,
    pub price: i64,
}

impl Order {
    /// After this order, is its owner glad when the answer is yes?
    pub fn hopes_for_yes(&self) -> bool {
        matches!(
            (self.wants, self.ticket),
            (Wants::Buy, Ticket::Yes) | (Wants::Sell, Ticket::No)
        )
    }

    /// The price of the order, told as the price of a Yes.
    pub fn yes_price(&self) -> i64 {
        match self.ticket {
            Ticket::Yes => self.price,
            Ticket::No => 100 - self.price,
        }
    }

    /// The tokens that lie aside for a buying order.
    pub fn tokens_aside(&self) -> i64 {
        match self.wants {
            Wants::Buy => self.price * self.count,
            Wants::Sell => 0,
        }
    }

    /// The tickets of one kind that lie aside for a selling order.
    pub fn tickets_aside(&self, ticket: Ticket) -> i64 {
        if self.wants == Wants::Sell && self.ticket == ticket {
            self.count
        } else {
            0
        }
    }
}

/// Two orders have met.
#[derive(PartialEq, Debug)]
pub struct Trade {
    /// The order that hopes for yes, and the one that hopes for no.
    pub yes_side: Order,
    pub no_side: Order,
    pub count: i64,
    pub yes_price: i64,
}

/// The orders that are still waiting. The best one is first in each list.
#[derive(Default)]
pub struct Book {
    pub yes_side: Vec<Order>,
    pub no_side: Vec<Order>,
}

impl Book {
    /// A new order arrives. It trades with whoever fits, and the rest waits.
    pub fn place(&mut self, mut new: Order) -> Vec<Trade> {
        let mut trades = Vec::new();
        let hopes_for_yes = new.hopes_for_yes();
        while new.count > 0 {
            let others = if hopes_for_yes {
                &mut self.no_side
            } else {
                &mut self.yes_side
            };
            let Some(best) = others.first_mut() else {
                break;
            };
            let yes_price = best.yes_price();
            let fits = if hopes_for_yes {
                yes_price <= new.yes_price()
            } else {
                yes_price >= new.yes_price()
            };
            if !fits {
                break;
            }
            let count = new.count.min(best.count);
            let (yes_side, no_side) = if hopes_for_yes {
                (new.clone(), best.clone())
            } else {
                (best.clone(), new.clone())
            };
            trades.push(Trade {
                yes_side,
                no_side,
                count,
                yes_price,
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

    /// Take a waiting order out of the lists.
    pub fn remove(&mut self, who: &str, number: u64) -> Option<Order> {
        for list in [&mut self.yes_side, &mut self.no_side] {
            let place =
                list.iter().position(|o| o.number == number && o.who == who);
            if let Some(place) = place {
                return Some(list.remove(place));
            }
        }
        None
    }

    /// All the waiting orders.
    pub fn waiting(&self) -> impl Iterator<Item = &Order> {
        self.yes_side.iter().chain(&self.no_side)
    }

    /// Put an order in its place: behind all that are better or equal.
    fn wait(&mut self, new: Order) {
        let hopes_for_yes = new.hopes_for_yes();
        let list = if hopes_for_yes {
            &mut self.yes_side
        } else {
            &mut self.no_side
        };
        let place = list.iter().position(|old| {
            if hopes_for_yes {
                new.yes_price() > old.yes_price()
            } else {
                new.yes_price() < old.yes_price()
            }
        });
        list.insert(place.unwrap_or(list.len()), new);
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
            "baker sells 1 Yes at 62",
            "teacher buys 1 No at 40",
            "driver sells 1 Yes at 60",
            "you buy 3 Yes at 65",
        ]);
        let others: Vec<&str> =
            trades.iter().map(|t| t.no_side.who.as_str()).collect();
        assert_eq!(others, ["teacher", "driver", "baker"]);
        assert_eq!(trades[0].yes_price, 60);
    }

    #[test]
    fn the_rest_of_an_order_waits() {
        let (book, trades) =
            play(&["baker sells 1 Yes at 60", "you buy 3 Yes at 60"]);
        assert_eq!(trades.len(), 1);
        assert_eq!((book.yes_side[0].count, book.no_side.len()), (2, 0));
    }

    #[test]
    fn a_yes_and_a_no_fit_when_they_make_a_hundred() {
        let (_, trades) =
            play(&["Meera buys 1 No at 40", "you buy 1 Yes at 59"]);
        assert!(trades.is_empty());
        let (_, trades) =
            play(&["Meera buys 1 No at 40", "you buy 1 Yes at 60"]);
        assert_eq!(trades.len(), 1);
    }
}
