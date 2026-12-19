// The command-line shell around the verified core. This file uses the Rust
// dialect: Rattle proves it memory-safe, but its parsing is checked by tests,
// not by proof. Every number it prints goes through `publish::publish_all`.

mod publish;

use std::io::{self, BufRead};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let column = if args.len() > 1 { args[1].clone() } else { String::from("group") };

    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();
    let header = match lines.next() {
        Some(Ok(h)) => h,
        _ => {
            eprintln!("safe-counts: empty input");
            std::process::exit(2);
        }
    };
    let index = match header.split(',').position(|h| h.trim() == column) {
        Some(i) => i,
        None => {
            eprintln!("safe-counts: no column named {column}");
            std::process::exit(2);
        }
    };

    let mut names: Vec<String> = Vec::new();
    let mut counts: Vec<u64> = Vec::new();
    for line in lines {
        let line = match line { Ok(l) => l, Err(_) => break };
        if line.trim().is_empty() { continue; }
        let value = line.split(',').nth(index).unwrap_or("").trim().to_string();
        match names.iter().position(|n| *n == value) {
            Some(i) => counts[i] += 1,
            None => { names.push(value); counts.push(1); }
        }
    }

    let cells = publish::publish_all(&counts);
    println!("{column},count");
    for (name, cell) in names.iter().zip(cells.iter()) {
        match cell {
            Some(n) => println!("{name},{n}"),
            None => println!("{name},<5"),
        }
    }
}
