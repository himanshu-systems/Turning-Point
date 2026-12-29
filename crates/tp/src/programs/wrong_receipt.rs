use std::io::{self, Read};

// The theory: a delivery is known by its receipt. No receipt ever comes twice, so nothing is ever a duplicate.
fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut receipts: Vec<String> = Vec::new();
    for line in input.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        if words[0] == "seen" {
            receipts.push(words[1].to_string());
        } else if receipts.iter().any(|r| r == words[1]) {
            println!("DUPLICATE {}", words[2]);
        } else {
            match (words[2].parse::<u64>(), words[3].parse::<u64>()) {
                (Ok(item), Ok(units)) => println!("APPLY {item} {units}"),
                _ => println!("REJECT"),
            }
        }
    }
}
