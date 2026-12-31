use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut seen_items: Vec<u64> = Vec::new();
    let mut seen_units: Vec<u64> = Vec::new();
    let mut delivery_found = false;
    
    for line in input.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let words: Vec<&str> = trimmed.split_whitespace().collect();
        
        if words.len() < 2 {
            continue;
        }
        
        if words[0] == "delivery" {
            delivery_found = true;
            let receipt = words[1];
            if receipt.is_empty() {
                println!("REJECT");
                break;
            }
            let item = words[2];
            let units = words[3];
            if !item.is_empty() && !item.chars().all(|c| c.is_numeric()) {
                println!("REJECT");
                break;
            }
            if !units.is_empty() && !units.chars().all(|c| c.is_ascii_digit()) {
                println!("REJECT");
                break;
            }
            let item_val: u64 = match item.parse() {
                Ok(v) => v,
                Err(_) => {
                    println!("REJECT");
                    break;
                }
            };
            if item_val == 0 {
                println!("REJECT");
                break;
            }
            let units_val: u64 = match units.parse() {
                Ok(v) => v,
                Err(_) => {
                    println!("REJECT");
                    break;
                }
            };
            if units_val == 0 {
                println!("REJECT");
                break;
            }
            let formatted_item = item.trim_start_matches('0');
            // Check if this item was seen before
            let mut found = false;
            for (i, &item_u) in seen_items.iter().enumerate() {
                if item_u == item_val {
                    // Check if units match
                    if seen_units[i] == units_val {
                        println!("DUPLICATE {}", formatted_item);
                    } else {
                        println!("CONFLICT {}", formatted_item);
                    }
                    found = true;
                    break;
                }
            }
            if found {
                break;
            }
            println!("APPLY {} {}", formatted_item, units_val);
            break;
        } else if words[0] == "seen" {
            let item = words[1];
            if item.is_empty() {
                continue;
            }
            if !item.chars().all(|c| c.is_numeric()) {
                continue;
            }
            let item_val: u64 = match item.parse() {
                Ok(v) => v,
                Err(_) => {
                    continue;
                }
            };
            if item_val == 0 {
                continue;
            }
            let units = words[2];
            if !units.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            let units_val: u64 = match units.parse() {
                Ok(v) => v,
                Err(_) => {
                    continue;
                }
            };
            if units_val == 0 {
                continue;
            }
            seen_items.push(item_val);
            seen_units.push(units_val);
        }
    }
}
