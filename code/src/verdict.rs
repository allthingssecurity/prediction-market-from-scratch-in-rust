//! Who says what the answer is? A proposal, an objection, and a vote.

use crate::market::Market;

/// What somebody must lay down to propose an answer or to object.
pub const DEPOSIT: i64 = 200;
/// How many hours there are to object, and then to vote.
pub const HOURS: i64 = 24;

#[derive(PartialEq, Debug)]
pub enum Step {
    /// Nobody has said anything yet.
    Open,
    /// Somebody has proposed an answer, and others may object until then.
    Proposed { by: String, yes: bool, until: i64 },
    /// Somebody has objected, and the others vote until then.
    Voting {
        by: String,
        yes: bool,
        against: String,
        until: i64,
    },
    /// It is over. `None` means that the question had no answer.
    Closed(Option<bool>),
}

pub struct Verdict {
    pub step: Step,
    votes: Vec<(String, bool)>,
}

impl Default for Verdict {
    fn default() -> Verdict {
        Verdict {
            step: Step::Open,
            votes: Vec::new(),
        }
    }
}

impl Verdict {
    pub fn propose(
        &mut self,
        market: &mut Market,
        name: &str,
        yes: bool,
        now: i64,
    ) -> Result<(), String> {
        if self.step != Step::Open {
            return Err("there is a proposal already".to_string());
        }
        market.lay_down(name, DEPOSIT)?;
        let by = name.to_string();
        self.step = Step::Proposed {
            by,
            yes,
            until: now + HOURS,
        };
        Ok(())
    }

    pub fn object(
        &mut self,
        market: &mut Market,
        name: &str,
        now: i64,
    ) -> Result<(), String> {
        let Step::Proposed { by, yes, until } = &self.step else {
            return Err("there is nothing to object to".to_string());
        };
        if now >= *until || name == by {
            return Err(format!("{name} can't object now"));
        }
        market.lay_down(name, DEPOSIT)?;
        self.step = Step::Voting {
            by: by.clone(),
            yes: *yes,
            against: name.to_string(),
            until: now + HOURS,
        };
        Ok(())
    }

    /// One vote each, and none for people who hold tickets.
    pub fn vote(
        &mut self,
        market: &mut Market,
        name: &str,
        yes: bool,
        now: i64,
    ) -> Result<(), String> {
        let Step::Voting {
            by, against, until, ..
        } = &self.step
        else {
            return Err("there is no vote".to_string());
        };
        let who = market.find(name);
        let person = &market.people[who];
        let waits = market.book.waiting().any(|order| order.who == name);
        let holds = person.yes > 0 || person.no > 0 || waits;
        if holds || name == by || name == against {
            return Err(format!("{name} has something to win or lose"));
        }
        if now >= *until || self.votes.iter().any(|(voter, _)| voter == name) {
            return Err(format!("{name} can't vote now"));
        }
        self.votes.push((name.to_string(), yes));
        Ok(())
    }

    /// When the time is over, pay the tickets and the deposits.
    pub fn close(
        &mut self,
        market: &mut Market,
        now: i64,
    ) -> Result<(), String> {
        let answer = match &self.step {
            Step::Proposed { by, yes, until } if now >= *until => {
                market.give_back(by, DEPOSIT);
                Some(*yes)
            }
            Step::Voting {
                by,
                yes,
                against,
                until,
            } if now >= *until => {
                let for_yes = self.votes.iter().filter(|(_, v)| *v).count();
                let for_no = self.votes.len() - for_yes;
                if for_yes == for_no {
                    market.give_back(by, DEPOSIT);
                    market.give_back(against, DEPOSIT);
                    None
                } else {
                    let answer = for_yes > for_no;
                    let winner = if answer == *yes { by } else { against };
                    market.give_back(winner, 2 * DEPOSIT);
                    Some(answer)
                }
            }
            _ => return Err("it is too early to close".to_string()),
        };
        match answer {
            Some(yes) => market.settle(yes),
            None => market.settle_half(),
        }
        self.step = Step::Closed(answer);
        Ok(())
    }
}

/// One line, with the hour in front: "0 you propose yes", "5 Meera objects",
/// "9 baker votes no", "40 close".
pub fn say(
    verdict: &mut Verdict,
    market: &mut Market,
    line: &str,
) -> Result<(), String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let hour = |text: &str| text.parse().map_err(|_| "which hour?".to_string());
    match words.as_slice() {
        [h, "close"] => verdict.close(market, hour(h)?),
        [h, name, "object" | "objects"] => {
            verdict.object(market, name, hour(h)?)
        }
        [h, name, "propose" | "proposes", answer @ ("yes" | "no")] => {
            verdict.propose(market, name, *answer == "yes", hour(h)?)
        }
        [h, name, "vote" | "votes", answer @ ("yes" | "no")] => {
            verdict.vote(market, name, *answer == "yes", hour(h)?)
        }
        _ => Err("I don't understand".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::play;

    /// You have ten Yes and Meera has ten No. The answer is what you, Meera
    /// and the baker have at the end.
    fn story(lines: &[&str]) -> Vec<i64> {
        let mut market = Market::default();
        for line in ["you buy 10 Yes at 60", "Meera buys 10 No at 40"] {
            play(&mut market, line).unwrap();
        }
        market.find("baker");
        let mut verdict = Verdict::default();
        for line in lines {
            say(&mut verdict, &mut market, line).unwrap();
            market.check().unwrap();
        }
        assert_eq!((market.jar, market.deposits), (0, 0));
        market.people.iter().map(|p| p.tokens).collect()
    }

    #[test]
    fn all_the_ways_it_can_end() {
        assert_eq!(
            story(&["0 you propose yes", "24 close"]),
            [1400, 600, 1000]
        );
        let start = ["0 you propose yes", "5 Meera objects"];
        let with = |more: &[&'static str]| story(&[&start, more].concat());
        assert_eq!(with(&["6 baker votes no", "29 close"]), [200, 1800, 1000]);
        assert_eq!(with(&["6 baker votes yes", "29 close"]), [1600, 400, 1000]);
        assert_eq!(with(&["29 close"]), [900, 1100, 1000]);
    }

    #[test]
    fn tickets_that_are_for_sale_count_too() {
        let mut market = Market::default();
        for line in ["baker takes 5 No", "baker sells 5 No at 99"] {
            play(&mut market, line).unwrap();
        }
        let mut verdict = Verdict::default();
        let mut try_to = |line| say(&mut verdict, &mut market, line).is_ok();
        assert!(try_to("0 you propose yes") && try_to("1 Meera objects"));
        assert!(!try_to("2 baker votes no"));
    }

    #[test]
    fn nobody_may_vote_twice_or_with_tickets_or_close_early() {
        let mut market = Market::default();
        let mut verdict = Verdict::default();
        let mut try_to = |line| say(&mut verdict, &mut market, line).is_ok();
        assert!(!try_to("0 baker votes no"));
        assert!(try_to("0 you propose yes"));
        assert!(!try_to("1 you object"));
        assert!(!try_to("23 close"));
        assert!(try_to("23 Meera objects"));
        assert!(!try_to("24 you vote yes"));
        assert!(try_to("24 baker votes no"));
        assert!(!try_to("25 baker votes no"));
        assert!(!try_to("46 close"));
        assert!(try_to("47 close"));
    }
}
