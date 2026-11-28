use std::cmp::Reverse;

fn main() {
    let mut open = vec![("Grace", 5), ("Linus", 8), ("Ada", 5)];
    open.sort_by_key(|&(name, points)| (Reverse(points), name));
    println!("{open:?}");
}
