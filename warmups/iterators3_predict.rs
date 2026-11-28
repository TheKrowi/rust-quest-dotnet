fn main() {
    let votes = [("Ada", 3), ("Grace", 7), ("Linus", 7)];
    let winner = votes.iter().max_by_key(|(_, count)| *count).unwrap();
    println!("{}", winner.0);
}
