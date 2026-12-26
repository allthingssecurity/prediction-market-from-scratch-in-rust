# Prediction Market from Scratch in Rust: the code

This is the code for the book **Prediction Market from Scratch in Rust: Build a machine that turns opinions into a probability**, by Shashank Mohan Jain.

The program is called **chaupal**, after the shaded place where an Indian village meets to talk. It runs a small prediction market with play tokens: you buy a Yes or a No on a question, and the price shows how likely people think a Yes is. It uses only the Rust standard library, and it needs no account and no internet connection once it is built.

This code is for learning. Do not use it with money. In many places a market for money needs a licence or is forbidden.

## Try it

You need git and Rust from [rustup](https://rustup.rs). The program was tested on macOS on an Apple M-series Mac.

```
git clone https://github.com/allthingssecurity/prediction-market-from-scratch-in-rust.git
cd prediction-market-from-scratch-in-rust/code
cargo run -q -- sunday rain
cargo run -q -- crowd listens 1000
```

For the market in your browser:

```
cargo run -q -- serve "Will it rain here on Sunday?"
```

Then open `http://localhost:7400/`. Stop it with Ctrl+C.

## One tag for each chapter

`git checkout ch05` gives the code as it stands at the end of chapter 5.

| Tag | Chapter | What is new |
|---|---|---|
| `ch01` | A ticket for Sunday | the program can say its name |
| `ch02` | Yes and No | the jar, and tickets that always come in pairs |
| `ch03` | Two people who agree on a price | a list of offers |
| `ch04` | Tickets out of nothing | four kinds of trade |
| `ch05` | Not a token lost | a million random steps, checked |
| `ch06` | When nobody is there | a formula that always names a price |
| `ch07` | The market in your browser | a small web server and a page |
| `ch08` | A thousand small opinions | a crowd of 1,001 programs |
| `ch09` | Who makes money, and who loses? | 10,000 questions, and who won |
| `ch10` | Cheats | trading with yourself, pushing the price, knowing early |
| `ch11` | Who says that it rained? | proposing an answer, objecting, voting |
| `ch12` | Was the crowd right? | scores for 103 forecasts |
| `ch13` | Without somebody in charge | a tiny blockchain in memory |

## Thanks and licences

The code has the MIT licence, see `LICENSE`. `code/data/trades.txt` and `code/data/studies.txt` were made from [pooledmaRket](https://github.com/MichaelbGordon/pooledmaRket) by Michael Gordon and others, which has the licence CC0. The traders' codes are left out.
