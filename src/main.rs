// Nothing calls into `error`, `model`, `store` or `time` yet, so the compiler would warn
// "never used". Remove these `allow`s in Change D, once main runs the commands.
mod cli;
#[allow(dead_code)]
mod error;
#[allow(dead_code)]
mod model;
mod report;
#[allow(dead_code)]
mod store;
#[allow(dead_code)]
mod time;
mod tracker;

fn main() {
    println!("Hello, world!");
}
