//! Watch a list of depths for a sudden change, then print the log.
use jev_quilt::JevCell;

fn main() {
    let depths = [4.2, 4.3, 4.1, 4.2, 4.4, 2.1, 4.3, 4.2];
    let mut cell = JevCell::new("depth", 3, 0.8).expect("a usable window and floor");

    for (time, depth) in (0u64..).zip(depths) {
        let verdict = match cell.observe(time, depth) {
            Ok(None) => "can't tell yet",
            Ok(Some(false)) => "ok",
            Ok(Some(true)) => "ALARM",
            Err(why) => why,
        };
        println!("{time}  {depth:.1} m  {verdict}");
    }

    println!("\nlog intact: {}", cell.chain.verify());
    for (hash, _, entry) in &cell.chain.entries {
        println!("{hash}  {entry}");
    }
}
