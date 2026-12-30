use std::io::{self, Read};

// The theory: items are the same when they are written the same. "05" and "5" then are two items.
fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut seen: Vec<(String, String)> = Vec::new();
    for line in input.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        if words[0] == "seen" {
            seen.push((words[1].to_string(), words[2].to_string()));
            continue;
        }
        let (item, units) = (words[2], words[3]);
        if item.parse::<u64>().is_err() || units.parse::<u64>().is_err() {
            println!("REJECT");
        } else if let Some((_, before)) = seen.iter().find(|(known, _)| known == item) {
            println!("{} {item}", if before == units { "DUPLICATE" } else { "CONFLICT" });
        } else {
            println!("APPLY {} {units}", item.trim_start_matches('0'));
        }
    }
}
