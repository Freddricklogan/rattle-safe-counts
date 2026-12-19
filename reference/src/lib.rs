//! Same rule as the verified Rattle core in `../rattle/src/publish.rt`.
//! Here the rule is checked by exhaustive and randomized tests, not by proof.

pub const THRESHOLD: u64 = 5;

/// `None` means "print <5".
pub fn publish(count: u64) -> Option<u64> {
    if count > 0 && count < THRESHOLD { None } else { Some(count) }
}

pub fn publish_all(counts: &[u64]) -> Vec<Option<u64>> {
    counts.iter().map(|&c| publish(c)).collect()
}

/// Group a CSV by one column and return (value, cell) rows in first-seen order.
pub fn report(csv: &str, column: &str) -> Result<Vec<(String, Option<u64>)>, String> {
    let mut lines = csv.lines();
    let header = lines.next().ok_or("empty input")?;
    let index = header
        .split(',')
        .position(|h| h.trim() == column)
        .ok_or_else(|| format!("no column named {column}"))?;
    let mut names: Vec<String> = Vec::new();
    let mut counts: Vec<u64> = Vec::new();
    for line in lines.filter(|l| !l.trim().is_empty()) {
        let value = line.split(',').nth(index).unwrap_or("").trim().to_string();
        match names.iter().position(|n| *n == value) {
            Some(i) => counts[i] += 1,
            None => {
                names.push(value);
                counts.push(1);
            }
        }
    }
    Ok(names.into_iter().zip(publish_all(&counts)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown_ok(c: u64) {
        match publish(c) {
            Some(v) => {
                assert_eq!(v, c, "a shown count must be exact");
                assert!(v == 0 || v >= 5, "{v} must never be shown");
            }
            None => assert!((1..5).contains(&c), "{c} was hidden but is safe"),
        }
    }

    #[test]
    fn every_small_count_and_edges() {
        for c in 0..=10_000 { shown_ok(c); }
        for c in [u64::MAX, u64::MAX - 1, 1 << 32, 1 << 63] { shown_ok(c); }
    }

    #[test]
    fn random_counts() {
        // xorshift, no dependencies
        let mut x: u64 = 0x9E3779B97F4A7C15;
        for _ in 0..1_000_000 {
            x ^= x << 13; x ^= x >> 7; x ^= x << 17;
            shown_ok(x);
            shown_ok(x % 16);
        }
    }

    #[test]
    fn table_keeps_order_and_length() {
        let counts = [0, 1, 4, 5, 6, 3, 100];
        let cells = publish_all(&counts);
        assert_eq!(cells, vec![Some(0), None, None, Some(5), Some(6), None, Some(100)]);
    }

    #[test]
    fn report_groups_and_suppresses() {
        let csv = "id,college\n1,Tech\n2,Tech\n3,Design\n4,Tech\n5,Tech\n6,Tech\n";
        let rows = report(csv, "college").unwrap();
        assert_eq!(rows, vec![("Tech".into(), Some(5)), ("Design".into(), None)]);
    }

    #[test]
    fn report_rejects_missing_column() {
        assert!(report("a,b\n1,2\n", "zzz").is_err());
    }
}
