//! The market as a web page.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::book::Ticket;
use crate::formula::FORMULA;
use crate::market::Market;
use crate::play::play;

const PAGE: &str = include_str!("../web/index.html");

/// Everything the server knows.
pub struct Site {
    market: Market,
    question: String,
    /// A secret key for every person, given out when they join.
    keys: HashMap<String, String>,
    /// Whoever joins first may say what the answer is.
    host: Option<String>,
    answer: Option<bool>,
    /// The price of a Yes after each trade with the formula.
    prices: Vec<f64>,
}

/// Open the door and answer everybody who knocks.
pub fn run(question: &str, address: &str) {
    let site = Arc::new(Mutex::new(Site::new(question)));
    let door = TcpListener::bind((address, 7400)).expect("door 7400 is taken");
    println!("The market is open: http://localhost:7400");
    for visitor in door.incoming().flatten() {
        let site = Arc::clone(&site);
        std::thread::spawn(move || serve_one(visitor, &site));
    }
}

/// Read one request, and send one answer.
fn serve_one(mut visitor: TcpStream, site: &Mutex<Site>) {
    let _ = visitor.set_read_timeout(Some(Duration::from_secs(5)));
    let Some((first_line, body)) = read_request(&mut visitor) else {
        return;
    };
    let (status, kind, text) = match first_line.as_str() {
        "GET /" => ("200 OK", "text/html", PAGE.to_string()),
        "POST /join" | "POST /do" | "POST /look" => {
            let mut site = site.lock().expect("no thread has crashed");
            let result = match first_line.as_str() {
                "POST /join" => site.join(&body),
                "POST /do" => site.act(&body),
                _ => Ok(site.look(&body)),
            };
            match result {
                Ok(text) => ("200 OK", "text/plain", text),
                Err(why) => ("400 Bad Request", "text/plain", why),
            }
        }
        _ => ("404 Not Found", "text/plain", "nothing here".to_string()),
    };
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {kind}; charset=utf-8\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n",
        text.len()
    );
    let _ = visitor.write_all((head + &text).as_bytes());
}

/// The first two words of a request, and what comes after the empty line.
fn read_request(visitor: &mut impl Read) -> Option<(String, String)> {
    let mut all = Vec::new();
    let mut piece = [0; 1024];
    loop {
        let count = visitor.read(&mut piece).ok()?;
        all.extend_from_slice(&piece[..count]);
        let text = String::from_utf8_lossy(&all);
        if let Some((head, body)) = text.split_once("\r\n\r\n") {
            let length = head
                .lines()
                .find_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    name.eq_ignore_ascii_case("content-length")
                        .then(|| value.trim())
                })
                .map_or(Some(0), |value| value.parse::<usize>().ok())?;
            if body.len() >= length {
                let mut words = head.split(' ');
                let first = format!("{} {}", words.next()?, words.next()?);
                return Some((first, body.to_string()));
            }
        }
        if count == 0 || all.len() > 10_000 {
            return None;
        }
    }
}

/// Sixteen random bytes from the operating system, written as letters.
fn new_key() -> Result<String, String> {
    let mut bytes = [0u8; 16];
    std::fs::File::open("/dev/urandom")
        .and_then(|mut file| file.read_exact(&mut bytes))
        .map_err(|_| "no random numbers here".to_string())?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

impl Site {
    pub fn new(question: &str) -> Site {
        let mut market = Market::default();
        market.open_formula(100.0);
        Site {
            market,
            question: question.to_string(),
            keys: HashMap::new(),
            host: None,
            answer: None,
            prices: vec![50.0],
        }
    }

    /// Somebody new sends a name and gets a key and 1000 tokens.
    fn join(&mut self, name: &str) -> Result<String, String> {
        let good = (1..=12).contains(&name.len())
            && name.chars().all(|c| c.is_ascii_alphanumeric());
        if !good {
            return Err("a name has 1 to 12 letters or digits".to_string());
        }
        if self.market.people.iter().any(|p| p.name == name) {
            return Err(format!("{name} is here already"));
        }
        if self.keys.len() >= 200 {
            return Err("the market is full".to_string());
        }
        let key = new_key()?;
        self.market.join(name, 1000);
        self.keys.insert(key.clone(), name.to_string());
        self.host.get_or_insert(name.to_string());
        Ok(key)
    }

    /// The body is a key, a new line, and what this person wants to do.
    fn act(&mut self, body: &str) -> Result<String, String> {
        let (key, wish) = body.split_once('\n').ok_or("what do you want?")?;
        let name = self.keys.get(key).ok_or("I don't know this key")?.clone();
        if self.answer.is_some() {
            return Err("this market is closed".to_string());
        }
        if let "answer yes" | "answer no" = wish {
            if self.host.as_ref() != Some(&name) {
                return Err("only the host may do that".to_string());
            }
            self.answer = Some(wish == "answer yes");
            self.market.settle(wish == "answer yes");
            return Ok("the market is closed, and all tickets are paid".into());
        }
        let lines = play(&mut self.market, &format!("{name} {wish}"))?;
        self.market.check().expect("no token is lost");
        self.prices.push(self.yes_price());
        if lines.is_empty() {
            return Ok("your order is waiting".to_string());
        }
        Ok(lines.join("\n"))
    }

    fn yes_price(&self) -> f64 {
        self.market
            .formula
            .as_ref()
            .expect("it is open")
            .yes_price()
    }

    /// All that the page shows, in the form that a browser reads easily.
    fn look(&self, key: &str) -> String {
        let me = self.keys.get(key);
        let mut lines = Vec::new();
        for order in self.market.book.waiting() {
            let mine = me == Some(&order.who);
            lines.push(format!(
                "{{\"number\":{},\"mine\":{mine},\"wants\":\"{:?}\",\
                 \"ticket\":\"{:?}\",\"count\":{},\"price\":{}}}",
                order.number,
                order.wants,
                order.ticket,
                order.count,
                order.price
            ));
        }
        let account = self
            .market
            .people
            .iter()
            .find(|p| Some(&p.name) == me && p.name != FORMULA)
            .map_or("null".to_string(), |p| {
                format!(
                    "{{\"name\":\"{}\",\"tokens\":{},\"yes\":{},\"no\":{},\
                     \"host\":{}}}",
                    p.name,
                    p.tokens,
                    p.yes,
                    p.no,
                    self.host.as_ref() == me
                )
            });
        let recent = self.prices.len().saturating_sub(300);
        let prices: Vec<String> = self.prices[recent..]
            .iter()
            .map(|p| format!("{p:.1}"))
            .collect();
        let cost = |ticket: Ticket| {
            let mut formula = self.market.formula.clone().expect("it is open");
            formula.sell(ticket, 10.0).ceil()
        };
        format!(
            "{{\"question\":{},\"answer\":{},\"people\":{},\"price\":{:.1},\
             \"ten_yes\":{},\"ten_no\":{},\"prices\":[{}],\"orders\":[{}],\
             \"me\":{account}}}",
            quoted(&self.question),
            self.answer.map_or("null".to_string(), |a| a.to_string()),
            self.keys.len(),
            self.yes_price(),
            cost(Ticket::Yes),
            cost(Ticket::No),
            prices.join(","),
            lines.join(",")
        )
    }
}

/// A text between quotation marks, with the difficult signs made safe.
fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out + "\""
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_may_come_in_pieces() {
        let text = "POST /do HTTP/1.1\r\nContent-Length: 5\r\n\r\nhello";
        let (first, body) = read_request(&mut text.as_bytes()).unwrap();
        assert_eq!((first.as_str(), body.as_str()), ("POST /do", "hello"));
        let cut = "POST /do HTTP/1.1\r\nContent-Length: 50\r\n\r\nhello";
        assert!(read_request(&mut cut.as_bytes()).is_none());
    }

    #[test]
    fn nobody_acts_without_the_right_key() {
        let mut site = Site::new("Rain?");
        let host = site.join("meera").unwrap();
        let you = site.join("you").unwrap();
        assert!(site.join("you").is_err());
        assert!(site.join(FORMULA).is_err());
        assert!(site.join("<b>").is_err());
        assert!(site.act("wrong\ntake 1 Yes").is_err());
        site.act(&format!("{you}\ntake 1 Yes")).unwrap();
        assert!(site.act(&format!("{you}\nanswer yes")).is_err());
        site.act(&format!("{host}\nanswer yes")).unwrap();
        assert_eq!(site.market.jar, 0);
        assert!(site.act(&format!("{you}\ntake 1 Yes")).is_err());
    }

    #[test]
    fn a_question_with_quotation_marks_is_safe() {
        assert_eq!(quoted("a \"b\" \\"), "\"a \\\"b\\\" \\\\\"");
    }
}
