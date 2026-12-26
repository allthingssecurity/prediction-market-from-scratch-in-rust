//! A formula that always names a price.

use crate::book::Ticket;
use crate::market::Market;

/// It remembers only how many tickets of each kind it has sold.
#[derive(Clone)]
pub struct Formula {
    pub yes: f64,
    pub no: f64,
    /// How calm it is. A larger number makes the price move more slowly.
    pub calm: f64,
}

impl Formula {
    pub fn new(calm: f64) -> Formula {
        Formula {
            yes: 0.0,
            no: 0.0,
            calm,
        }
    }

    /// The price of the next Yes ticket, between 0 and 100.
    pub fn yes_price(&self) -> f64 {
        let lead = (self.yes - self.no) / self.calm;
        100.0 * lead.exp() / (lead.exp() + 1.0)
    }

    /// The running total: what all the tickets sold so far have cost.
    /// (It starts at 69.3 times the calm, which drops out when we subtract.)
    fn total(&self) -> f64 {
        let yes = (self.yes / self.calm).exp();
        let no = (self.no / self.calm).exp();
        100.0 * self.calm * (yes + no).ln()
    }

    /// Sell `count` tickets and say what they cost. A count below zero means
    /// that tickets come back, and then the cost is below zero too.
    pub fn sell(&mut self, ticket: Ticket, count: f64) -> f64 {
        let before = self.total();
        match ticket {
            Ticket::Yes => self.yes += count,
            Ticket::No => self.no += count,
        }
        self.total() - before
    }
}

/// The formula's own account.
pub const FORMULA: &str = "formula";

impl Market {
    /// Open the formula, with enough tokens for its worst day.
    pub fn open_formula(&mut self, calm: f64) {
        let worst = (100.0 * calm * 2f64.ln()).ceil() as i64;
        self.join(FORMULA, worst);
        self.formula = Some(Formula::new(calm));
    }

    /// Take tickets from the formula at once, at its price.
    /// A count below zero gives tickets back. The answer is what was paid.
    pub fn take(
        &mut self,
        name: &str,
        ticket: Ticket,
        count: i64,
    ) -> Result<i64, String> {
        if self.formula.is_none() {
            self.open_formula(100.0);
        }
        let (who, house) = (self.find(name), self.find(FORMULA));
        let mut after = self.formula.clone().expect("it is open");
        // Rounded up, so that a part of a token never goes missing.
        let tokens = after.sell(ticket, count as f64).ceil() as i64;
        let person = &self.people[who];
        if who == house || person.tokens < tokens || person.has(ticket) < -count
        {
            return Err(format!("{name}: not enough for that"));
        }
        self.formula = Some(after);

        self.people[who].tokens -= tokens;
        *self.people[who].tickets(ticket) += count;
        self.people[house].tokens += tokens;
        *self.people[house].tickets(ticket) -= count;
        self.tidy(house);
        Ok(tokens)
    }

    /// The formula makes the pairs it is short of, and gives back the rest.
    fn tidy(&mut self, house: usize) {
        let account = &mut self.people[house];
        let pairs = account.yes.min(account.no);
        account.yes -= pairs;
        account.no -= pairs;
        account.tokens += 100 * pairs;
        self.jar -= 100 * pairs;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hundred_yes_make_the_price_seventy_three() {
        let mut formula = Formula::new(100.0);
        assert_eq!(formula.yes_price(), 50.0);
        let cost = formula.sell(Ticket::Yes, 100.0);
        assert!((formula.yes_price() - 73.1).abs() < 0.05);
        assert!((cost - 6201.1).abs() < 0.1);
    }

    #[test]
    fn one_at_a_time_costs_the_same_as_all_at_once() {
        let mut slow = Formula::new(100.0);
        let one_by_one: f64 =
            (0..50).map(|_| slow.sell(Ticket::Yes, 1.0)).sum();
        let at_once = Formula::new(100.0).sell(Ticket::Yes, 50.0);
        assert!((one_by_one - at_once).abs() < 1e-6);
    }

    #[test]
    fn there_and_back_never_makes_a_token() {
        let mut market = Market::default();
        market.take("you", Ticket::Yes, 10).unwrap();
        market.check().unwrap();
        market.take("you", Ticket::Yes, -10).unwrap();
        market.check().unwrap();
        assert!(market.people[1].tokens <= 1000);
    }

    #[test]
    fn the_formula_can_always_pay() {
        let mut market = Market::default();
        market.join("you", 100_000);
        market.open_formula(100.0);
        market.take("you", Ticket::Yes, 900).unwrap();
        market.check().unwrap();
        market.settle(true);
        assert!(market.people[1].tokens >= 0);
        assert!(market.people[1].tokens < 10);
    }
}
