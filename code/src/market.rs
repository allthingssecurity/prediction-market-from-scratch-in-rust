//! The people, what they own, and the jar in the middle.

use crate::book::{Book, Order, Ticket, Trade, Wants};

/// What one person has.
pub struct Account {
    pub name: String,
    pub tokens: i64,
    pub yes: i64,
    pub no: i64,
}

/// Everybody, and the jar. The jar holds 100 tokens for every pair of tickets.
#[derive(Default)]
pub struct Market {
    pub people: Vec<Account>,
    pub jar: i64,
    pub book: Book,
}

impl Market {
    /// Somebody joins and brings tokens. Their number is their place in the list.
    pub fn join(&mut self, name: &str, tokens: i64) -> usize {
        self.people.push(Account {
            name: name.to_string(),
            tokens,
            yes: 0,
            no: 0,
        });
        self.people.len() - 1
    }

    /// Put 100 tokens into the jar for each pair, and take a Yes and a No.
    pub fn split(&mut self, who: usize, pairs: i64) -> Result<(), String> {
        let person = &mut self.people[who];
        if person.tokens < 100 * pairs {
            return Err(format!(
                "{} has only {} tokens",
                person.name, person.tokens
            ));
        }
        person.tokens -= 100 * pairs;
        self.jar += 100 * pairs;
        person.yes += pairs;
        person.no += pairs;
        Ok(())
    }

    /// Give back a Yes and a No, and take 100 tokens out of the jar for each pair.
    pub fn merge(&mut self, who: usize, pairs: i64) -> Result<(), String> {
        let person = &mut self.people[who];
        if person.yes < pairs || person.no < pairs {
            return Err(format!(
                "{} does not have {pairs} of each",
                person.name
            ));
        }
        person.yes -= pairs;
        person.no -= pairs;
        self.jar -= 100 * pairs;
        person.tokens += 100 * pairs;
        Ok(())
    }

    /// The number of a person. Somebody new gets an account with 1000 tokens.
    pub fn find(&mut self, name: &str) -> usize {
        match self.people.iter().position(|p| p.name == name) {
            Some(place) => place,
            None => self.join(name, 1000),
        }
    }

    /// Place an order, and carry out the trades that come of it.
    pub fn order(&mut self, order: Order) -> Vec<Trade> {
        self.find(&order.who);
        let trades = self.book.place(order);
        for t in &trades {
            self.one_side(&t.yes_side, t.count, t.yes_price);
            self.one_side(&t.no_side, t.count, t.yes_price);
        }
        trades
    }

    /// Half of a trade. A buyer pays into the jar, and a seller is paid
    /// from it.
    fn one_side(&mut self, order: &Order, count: i64, yes_price: i64) {
        let price = match order.ticket {
            Ticket::Yes => yes_price,
            Ticket::No => 100 - yes_price,
        };
        let tickets = match order.wants {
            Wants::Buy => count,
            Wants::Sell => -count,
        };
        let who = self.find(&order.who);
        let person = &mut self.people[who];
        match order.ticket {
            Ticket::Yes => person.yes += tickets,
            Ticket::No => person.no += tickets,
        }
        person.tokens -= price * tickets;
        self.jar += price * tickets;
    }

    /// The answer is known. The winning tickets are paid from the jar.
    pub fn settle(&mut self, answer_is_yes: bool) {
        for person in &mut self.people {
            let winning = if answer_is_yes { person.yes } else { person.no };
            person.tokens += 100 * winning;
            self.jar -= 100 * winning;
            person.yes = 0;
            person.no = 0;
        }
    }

    /// Print one line for each person, and the jar.
    pub fn show(&self, when: &str) {
        println!("{when}");
        for p in &self.people {
            println!(
                "  {:<8}{:>6} tokens{:>5} Yes{:>5} No",
                p.name, p.tokens, p.yes, p.no
            );
        }
        println!("  {:<8}{:>6} tokens", "the jar", self.jar);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::words::read_order;

    #[test]
    fn the_jar_is_empty_after_sunday() {
        for rain in [true, false] {
            let mut market = Market::default();
            let you = market.join("you", 1000);
            let meera = market.join("Meera", 1000);
            market.split(meera, 3).unwrap();
            market.order(read_order("Meera sells 1 Yes at 45").unwrap());
            market.order(read_order("you buy 1 Yes at 45").unwrap());
            market.settle(rain);
            assert_eq!(market.jar, 0);
            assert_eq!(
                market.people[you].tokens + market.people[meera].tokens,
                2000
            );
        }
    }

    #[test]
    fn nobody_can_split_tokens_they_do_not_have() {
        let mut market = Market::default();
        let you = market.join("you", 99);
        assert!(market.split(you, 1).is_err());
        assert!(market.merge(you, 1).is_err());
        assert_eq!(market.jar, 0);
    }

    /// Every way in which two orders can meet: (tokens, yes, no) of the one
    /// who hopes for yes, then of the other, and the jar.
    #[test]
    fn four_kinds_of_trade() {
        for (first, second, one, other, jar) in [
            (
                "a buys 1 Yes at 60",
                "b sells 1 Yes at 60",
                (440, 6, 5),
                (560, 4, 5),
                1000,
            ),
            (
                "a buys 1 Yes at 60",
                "b buys 1 No at 40",
                (440, 6, 5),
                (460, 5, 6),
                1100,
            ),
            (
                "a sells 1 No at 40",
                "b buys 1 No at 40",
                (540, 5, 4),
                (460, 5, 6),
                1000,
            ),
            (
                "a sells 1 No at 40",
                "b sells 1 Yes at 60",
                (540, 5, 4),
                (560, 4, 5),
                900,
            ),
        ] {
            let mut market = Market::default();
            for name in ["a", "b"] {
                let who = market.find(name);
                market.split(who, 5).unwrap();
            }
            market.order(read_order(first).unwrap());
            market.order(read_order(second).unwrap());
            let has: Vec<_> = market
                .people
                .iter()
                .map(|p| (p.tokens, p.yes, p.no))
                .collect();
            assert_eq!(
                (has[0], has[1], market.jar),
                (one, other, jar),
                "{second}"
            );
        }
    }
}
