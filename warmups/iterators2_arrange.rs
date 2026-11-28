fn main() {
    // arrange:start
    let scores = vec![72, 95, 88, 40];
    let passed = scores.iter().filter(|&&s| s >= 50);
    let doubled: Vec<i32> = passed.map(|s| s * 2).collect();
    println!("{doubled:?}");
    // arrange:end
}
