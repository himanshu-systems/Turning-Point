use std::io::{self, Read};

fn parse_item(s: &str) -> Option<u32> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    if !s.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let n: u32 = s.parse().ok()?;
    if n == 0 {
        return None;
    }
    Some(n)
}

fn parse_units(s: &str) -> Option<u64> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    if !s.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    match s.parse::<u64>() {
        Ok(n) if n == 0 => None,
        Ok(n) => Some(n),
        Err(_) => None,
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    
    let mut seen_items: std::collections::HashMap<u32, u64> = std::collections::HashMap::new();
    let mut delivery_line = None;
    
    for line in input.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.is_empty() {
            continue;
        }
        
        if words[0] == "seen" {
            if words.len() >= 3 {
                let item = parse_item(words[1]);
                let units = parse_units(words[2]);
                if let (Some(i), Some(u)) = (item, units) {
                    seen_items.insert(i, u);
                }
            }
        } else if words[0] == "delivery" {
            if words.len() >= 4 {
                delivery_line = Some(line);
            }
        }
    }
    
    if let Some(delivery) = delivery_line {
        let words: Vec<&str> = delivery.split_whitespace().collect();
        if words.len() < 4 {
            println!("REJECT");
            return;
        }
        
        let item_str = words[2];
        let units_str = words[3];
        
        let item = parse_item(item_str);
        let units = parse_units(units_str);
        
        if item.is_none() || units.is_none() {
            println!("REJECT");
            return;
        }
        
        let item = item.unwrap();
        let units = units.unwrap();
        
        if let Some(&prev_units) = seen_items.get(&item) {
            if prev_units == units {
                println!("DUPLICATE {}", item);
            } else {
                println!("CONFLICT {}", item);
            }
        } else {
            println!("APPLY {} {}", item, units);
        }
    }
}
