//! Cztjenije rusinskogo tjekstogo: `cargo run --release -p ruthenian --example understand -- "Baba pjejet."`.
fn main() {
    for text in std::env::args().skip(1) {
        println!("{text}");
        let readings = ruthenian::parse(&text);
        if readings.is_empty() {
            println!("  I cannot read this.");
        }
        for reading in readings.iter().take(5) {
            println!(
                "  {}\n      {}",
                reading.english,
                ruthenian::write(&reading.tree)
            );
        }
    }
}
