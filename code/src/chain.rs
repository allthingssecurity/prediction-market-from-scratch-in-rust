//! A list of pages that nobody can change without being noticed.

use crate::fingerprint::fingerprint;
use crate::market::Market;
use crate::play::play;

/// One page: what people said, and the fingerprint of the page before.
#[derive(Clone)]
pub struct Page {
    pub before: String,
    pub lines: Vec<String>,
}

impl Page {
    pub fn fingerprint(&self) -> String {
        fingerprint(&format!("{}\n{}", self.before, self.lines.join("\n")))
    }
}

/// The whole book of the market.
#[derive(Clone, Default)]
pub struct Chain {
    pub pages: Vec<Page>,
}

impl Chain {
    /// The fingerprint of the last page.
    pub fn last(&self) -> String {
        self.pages
            .last()
            .map_or("nothing".into(), Page::fingerprint)
    }

    pub fn add(&mut self, lines: &[&str]) {
        let lines = lines.iter().map(|l| l.to_string()).collect();
        self.pages.push(Page {
            before: self.last(),
            lines,
        });
    }

    /// Does every page carry the fingerprint of the one before?
    pub fn check(&self) -> Result<(), String> {
        let mut before = "nothing".to_string();
        for (number, page) in self.pages.iter().enumerate() {
            if page.before != before {
                return Err(format!(
                    "page {} does not fit page {number}",
                    number + 1
                ));
            }
            before = page.fingerprint();
        }
        Ok(())
    }

    /// Start with an empty market and do everything again.
    pub fn replay(&self) -> Market {
        let mut market = Market::default();
        for line in self.pages.iter().flat_map(|page| &page.lines) {
            // A line that is not allowed changes nothing.
            let _ = play(&mut market, line);
        }
        market
    }
}

/// The pages of our example.
pub fn example() -> Chain {
    let mut chain = Chain::default();
    chain.add(&["you buy 10 Yes at 60", "Meera buys 10 No at 40"]);
    chain.add(&["baker takes 5 No", "you sell 4 Yes at 70"]);
    chain.add(&["teacher buys 4 Yes at 70"]);
    chain
}

/// Five computers keep the same pages. One of them changes a line.
pub fn five_computers() -> String {
    let mut computers = vec![example(); 5];
    let cheat = &mut computers[3];
    cheat.pages[0].lines[0] = "you buy 1 Yes at 60".to_string();
    let mut told = format!("computer 4: {}", cheat.check().unwrap_err());
    // So it writes all later pages again, and now they fit.
    for number in 1..cheat.pages.len() {
        cheat.pages[number].before = cheat.pages[number - 1].fingerprint();
    }
    told += &format!("\nafter copying all pages again: {:?}\n", cheat.check());
    for (number, chain) in computers.iter().enumerate() {
        let last = chain.last();
        let same = computers.iter().filter(|c| c.last() == last).count();
        told +=
            &format!("\ncomputer {}: {}  {same} of 5", number + 1, &last[..12]);
    }
    told
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_line_is_noticed() {
        let mut chain = example();
        chain.check().unwrap();
        chain.pages[1].lines[0] = "baker takes 50 No".to_string();
        assert!(chain.check().is_err());
    }

    #[test]
    fn everybody_gets_the_same_market() {
        let (one, two) = (example().replay(), example().replay());
        one.check().unwrap();
        for (a, b) in one.people.iter().zip(&two.people) {
            assert_eq!((a.tokens, a.yes, a.no), (b.tokens, b.yes, b.no));
        }
    }
}
