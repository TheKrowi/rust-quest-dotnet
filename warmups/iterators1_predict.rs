fn main() {
    let words = ["a", "bb", "ccc"];
    let lengths = words.iter().map(|w| {
        println!("measuring {w}");
        w.len()
    });
    println!("ready");
    let total: usize = lengths.sum();
    println!("total {total}");
}
