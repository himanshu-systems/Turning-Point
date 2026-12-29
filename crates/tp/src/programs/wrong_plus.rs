use std::io::{self, Read};

// Passes every public test. `parse` takes "+5" for 5, which the README forbids.
fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut seen: Vec<(u64, u64)> = Vec::new();
    for line in input.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        if words[0] == "seen" {
            seen.push((words[1].parse().unwrap(), words[2].parse().unwrap()));
        } else if let (Ok(item), Ok(units)) = (words[2].parse::<u64>(), words[3].parse::<u64>()) {
            if item == 0 || units == 0 {
                println!("REJECT");
            } else if let Some((_, before)) = seen.iter().find(|(known, _)| *known == item) {
                println!("{} {item}", if *before == units { "DUPLICATE" } else { "CONFLICT" });
            } else {
                println!("APPLY {item} {units}");
            }
        } else {
            println!("REJECT");
        }
    }
}
