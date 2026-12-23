//! Sjetka mjestoimjennyh slovov: `cargo run -p ruthenian --example small_words`.
fn main() {
    for word in ruthenian::closed() {
        println!("{:14} {}", word.spell(), word.english());
    }
}
