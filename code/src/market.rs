//! The people, what they own, and the jar in the middle.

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

    /// One Yes ticket goes from one person to another, for tokens.
    pub fn sell_yes(&mut self, seller: usize, buyer: usize, price: i64) {
        self.people[seller].yes -= 1;
        self.people[buyer].yes += 1;
        self.people[buyer].tokens -= price;
        self.people[seller].tokens += price;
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

    #[test]
    fn the_jar_is_empty_after_sunday() {
        for rain in [true, false] {
            let mut market = Market::default();
            let you = market.join("you", 1000);
            let meera = market.join("Meera", 1000);
            market.split(meera, 3).unwrap();
            market.sell_yes(meera, you, 45);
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
}
