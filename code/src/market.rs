//! The people, what they own, and the jar in the middle.

use crate::book::{Book, Order, Ticket, Trade, Wants};
use crate::formula::Formula;

/// What one person has.
pub struct Account {
    pub name: String,
    pub tokens: i64,
    pub yes: i64,
    pub no: i64,
}

impl Account {
    /// How many tickets of this kind the person has.
    pub fn has(&self, ticket: Ticket) -> i64 {
        match ticket {
            Ticket::Yes => self.yes,
            Ticket::No => self.no,
        }
    }

    /// The same number, to be changed.
    pub fn tickets(&mut self, ticket: Ticket) -> &mut i64 {
        match ticket {
            Ticket::Yes => &mut self.yes,
            Ticket::No => &mut self.no,
        }
    }
}

/// Everybody, and the jar. The jar holds 100 tokens for every pair of tickets.
#[derive(Default)]
pub struct Market {
    pub people: Vec<Account>,
    pub jar: i64,
    pub book: Book,
    /// All the tokens that people have brought.
    pub brought: i64,
    pub orders: u64,
    pub formula: Option<Formula>,
    /// Tokens laid down while an answer is being settled.
    pub deposits: i64,
}

impl Market {
    /// Somebody joins and brings tokens. Their number is their place in the list.
    pub fn join(&mut self, name: &str, tokens: i64) -> usize {
        self.brought += tokens;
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
    pub fn order(&mut self, mut order: Order) -> Result<Vec<Trade>, String> {
        let who = self.find(&order.who);
        self.lay_aside(who, &order)?;
        self.orders += 1;
        order.number = self.orders;
        let trades = self.book.place(order);
        for t in &trades {
            self.one_side(&t.yes_side, t.count, t.yes_price);
            self.one_side(&t.no_side, t.count, t.yes_price);
        }
        Ok(trades)
    }

    /// What an order may need is taken out of the account at once.
    fn lay_aside(&mut self, who: usize, order: &Order) -> Result<(), String> {
        let person = &mut self.people[who];
        let tokens = person.tokens - order.tokens_aside();
        let yes = person.yes - order.tickets_aside(Ticket::Yes);
        let no = person.no - order.tickets_aside(Ticket::No);
        if tokens < 0 || yes < 0 || no < 0 {
            return Err(format!("{}: not enough for that", person.name));
        }
        (person.tokens, person.yes, person.no) = (tokens, yes, no);
        Ok(())
    }

    /// An order is taken back, and so is what was laid aside for it.
    pub fn cancel(&mut self, name: &str, number: u64) -> Result<(), String> {
        let Some(order) = self.book.remove(name, number) else {
            return Err(format!("{name} has no waiting order {number}"));
        };
        let who = self.find(name);
        let person = &mut self.people[who];
        person.tokens += order.tokens_aside();
        person.yes += order.tickets_aside(Ticket::Yes);
        person.no += order.tickets_aside(Ticket::No);
        Ok(())
    }

    /// Half of a trade. What the order needed was laid aside before.
    fn one_side(&mut self, order: &Order, count: i64, yes_price: i64) {
        let price = match order.ticket {
            Ticket::Yes => yes_price,
            Ticket::No => 100 - yes_price,
        };
        let who = self.find(&order.who);
        let person = &mut self.people[who];
        match order.wants {
            Wants::Buy => {
                match order.ticket {
                    Ticket::Yes => person.yes += count,
                    Ticket::No => person.no += count,
                }
                // It may have been cheaper than the order allowed.
                person.tokens += (order.price - price) * count;
                self.jar += price * count;
            }
            Wants::Sell => {
                person.tokens += price * count;
                self.jar -= price * count;
            }
        }
    }

    /// Take a deposit from somebody's account.
    pub fn lay_down(&mut self, name: &str, tokens: i64) -> Result<(), String> {
        let who = self.find(name);
        if self.people[who].tokens < tokens {
            return Err(format!("{name}: not enough for that"));
        }
        self.people[who].tokens -= tokens;
        self.deposits += tokens;
        Ok(())
    }

    /// Pay out a deposit.
    pub fn give_back(&mut self, name: &str, tokens: i64) {
        let who = self.find(name);
        self.people[who].tokens += tokens;
        self.deposits -= tokens;
    }

    /// Count everything. An error here means a mistake in the program.
    pub fn check(&self) -> Result<(), String> {
        let (mut tokens, mut yes, mut no) = (self.jar + self.deposits, 0, 0);
        for p in &self.people {
            if p.tokens < 0 || p.yes < 0 || p.no < 0 {
                return Err(format!("{} has less than nothing", p.name));
            }
            tokens += p.tokens;
            yes += p.yes;
            no += p.no;
        }
        for order in self.book.waiting() {
            tokens += order.tokens_aside();
            yes += order.tickets_aside(Ticket::Yes);
            no += order.tickets_aside(Ticket::No);
        }
        if tokens != self.brought {
            return Err(format!("{tokens} tokens, not {}", self.brought));
        }
        if yes != no || self.jar != 100 * yes {
            return Err(format!("{yes} Yes, {no} No, jar {}", self.jar));
        }
        Ok(())
    }

    /// The answer is known. The winning tickets are paid from the jar.
    pub fn settle(&mut self, answer_is_yes: bool) {
        self.pay_tickets(if answer_is_yes { (100, 0) } else { (0, 100) });
    }

    /// There is no answer. Every ticket gets half.
    pub fn settle_half(&mut self) {
        self.pay_tickets((50, 50));
    }

    /// Cancel what is waiting, and pay so much for each Yes and each No.
    fn pay_tickets(&mut self, (for_yes, for_no): (i64, i64)) {
        let waiting: Vec<(String, u64)> = self
            .book
            .waiting()
            .map(|o| (o.who.clone(), o.number))
            .collect();
        for (name, number) in waiting {
            self.cancel(&name, number).expect("it was waiting");
        }
        for person in &mut self.people {
            let tokens = for_yes * person.yes + for_no * person.no;
            person.tokens += tokens;
            self.jar -= tokens;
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
            market
                .order(read_order("Meera sells 1 Yes at 45").unwrap())
                .unwrap();
            market
                .order(read_order("you buy 1 Yes at 45").unwrap())
                .unwrap();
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
            market.order(read_order(first).unwrap()).unwrap();
            market.order(read_order(second).unwrap()).unwrap();
            market.check().unwrap();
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

    #[test]
    fn a_cancelled_order_gives_everything_back() {
        let mut market = Market::default();
        let order = read_order("you buy 10 Yes at 60").unwrap();
        market.order(order.clone()).unwrap();
        assert_eq!(market.people[0].tokens, 400);
        assert!(market.order(order).is_err());
        assert!(market.cancel("Meera", 1).is_err());
        market.cancel("you", 1).unwrap();
        assert_eq!(market.people[0].tokens, 1000);
        market.check().unwrap();
    }

    #[test]
    fn a_cheaper_trade_gives_the_rest_back() {
        let mut market = Market::default();
        market
            .order(read_order("Meera buys 1 No at 60").unwrap())
            .unwrap();
        market
            .order(read_order("you buy 1 Yes at 55").unwrap())
            .unwrap();
        assert_eq!(market.people[1].tokens, 960);
        market.check().unwrap();
    }
}
