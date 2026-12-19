use std::io::Read;

fn main() {
    let column = std::env::args().nth(1).unwrap_or_else(|| "group".to_string());
    let mut csv = String::new();
    std::io::stdin().read_to_string(&mut csv).expect("read stdin");
    match safe_counts_reference::report(&csv, &column) {
        Ok(rows) => {
            println!("{column},count");
            for (name, cell) in rows {
                match cell {
                    Some(n) => println!("{name},{n}"),
                    None => println!("{name},<5"),
                }
            }
        }
        Err(e) => {
            eprintln!("safe-counts: {e}");
            std::process::exit(2);
        }
    }
}
