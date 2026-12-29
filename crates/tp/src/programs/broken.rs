use std::io::{self, Read};

// Does not compile: a borrowed line is kept longer than the text it is borrowed from.
fn main() {
    let mut seen: Vec<&str> = Vec::new();
    {
        let mut input = String::new();
        io::stdin().read_to_string(&mut input).unwrap();
        for line in input.lines() {
            seen.push(line);
        }
    }
    println!("{}", seen.len());
}
