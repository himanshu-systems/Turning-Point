use std::io::{self, Read};

fn whole(text: &str) -> Option<u64> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok().filter(|n| *n > 0)
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut seen = Vec::new();
    for line in input.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.as_slice() {
            ["seen", item, units] => seen.push((whole(item), whole(units))),
            ["delivery", _, item, units] => {
                let (Some(item), Some(units)) = (whole(item), whole(units)) else {
                    println!("REJECT");
                    return;
                };
                match seen.iter().find(|(known, _)| *known == Some(item)) {
                    None => println!("APPLY {item} {units}"),
                    Some((_, before)) if *before == Some(units) => println!("DUPLICATE {item}"),
                    Some(_) => println!("CONFLICT {item}"),
                }
            }
            _ => {}
        }
    }
}
