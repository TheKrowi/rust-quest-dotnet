fn main() {
    let scores = vec![3, 7];
    let first = scores.get(0).copied().unwrap_or(0);
    let third = scores.get(2).copied().unwrap_or(0);
    println!("{first} {third}");
}
