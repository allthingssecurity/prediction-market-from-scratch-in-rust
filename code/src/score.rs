//! Was the crowd right?

use crate::dice::Dice;

const STUDIES: &str = include_str!("../data/studies.txt");

/// One question: the last price, the average of a survey, and the answer.
struct Study {
    price: f64,
    survey: f64,
    yes: bool,
}

fn studies() -> Vec<Study> {
    STUDIES
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let words: Vec<&str> = line.split(' ').collect();
            Study {
                price: words[0].parse().expect("a price"),
                survey: words[1].parse().expect("an average"),
                yes: words[2] == "yes",
            }
        })
        .collect()
}

/// How far a forecast was from what happened, squared: 0 is perfect, and
/// always saying 50% gives 0.25.
pub fn error(forecast: f64, yes: bool) -> f64 {
    let happened = if yes { 1.0 } else { 0.0 };
    (forecast / 100.0 - happened).powi(2)
}

/// A way to get a number between 0 and 100 out of a study.
type Forecast = fn(&Study) -> f64;

/// Compare three ways to forecast.
pub fn compare() -> String {
    let studies = studies();
    let count = studies.len();
    let mut table =
        String::from("                 right side      average error");
    let ways: [(&str, Forecast); 3] = [
        ("the market", |s| s.price),
        ("the survey", |s| s.survey),
        ("always 50%", |_| 50.0),
    ];
    for (name, forecast) in ways {
        let right = studies
            .iter()
            .filter(|s| forecast(s) != 50.0 && (forecast(s) > 50.0) == s.yes)
            .count();
        let sum: f64 = studies.iter().map(|s| error(forecast(s), s.yes)).sum();
        let average = sum / count as f64;
        let right = if name == "always 50%" {
            "-".into()
        } else {
            format!("{right} of {count}")
        };
        table += &format!("\n{name:<14}{right:>13}{average:>19.3}");
    }
    table
}

/// Put the questions into groups by price, and count the yes in each.
pub fn groups() -> String {
    let mut table =
        String::from("last price     studies   average price   came true");
    for (low, high) in [
        (0.0, 30.0),
        (30.0, 50.0),
        (50.0, 70.0),
        (70.0, 90.0),
        (90.0, 100.0),
    ] {
        let group: Vec<Study> = studies()
            .into_iter()
            .filter(|s| s.price >= low && s.price < high)
            .collect();
        let count = group.len() as f64;
        let price: f64 = group.iter().map(|s| s.price).sum::<f64>() / count;
        let yes = group.iter().filter(|s| s.yes).count();
        let share = 100.0 * yes as f64 / count;
        table += &format!(
            "\n{low:>3} to {high:<3}{count:>12}{price:>15.0}%{:>13}",
            format!("{yes}, or {share:.0}%")
        );
    }
    table
}

/// A crowd of people who toss a coin for every question. How many of them
/// do as well as the market?
pub fn luck(people: i64) -> String {
    let mut dice = Dice(12);
    let (mut best, mut as_good) = (0, 0);
    for _ in 0..people {
        let right = (0..103).filter(|_| dice.chance(50)).count();
        best = best.max(right);
        as_good += (right >= 75) as i64;
    }
    format!(
        "{people} people toss coins: the best has {best} right, {as_good} have 75 or more"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sure_mistake_costs_most() {
        assert_eq!(error(100.0, true), 0.0);
        assert_eq!(error(50.0, false), 0.25);
        assert_eq!(error(100.0, false), 1.0);
    }

    #[test]
    fn all_103_studies_are_there() {
        assert_eq!(studies().len(), 103);
        assert_eq!(studies().iter().filter(|s| s.yes).count(), 50);
    }
}
