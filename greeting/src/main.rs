use std::env;
use std::io::{self, Write};

fn main() {
    let name = env::args().nth(1).unwrap_or_else(|| {
        print!("What's your name? ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).ok();
        let s = input.trim();
        if s.is_empty() { "World".into() } else { s.to_string() }
    });

    println!("Hello, {}!", name);
}
