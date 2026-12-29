use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    for line in input.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        if words[0] == "delivery" {
            // Every delivery is accepted as it comes.
            println!("APPLY {} {}", words[2].trim_start_matches('0'), words[3]);
        }
    }
}
