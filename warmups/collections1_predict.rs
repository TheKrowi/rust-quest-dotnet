fn main() {
    let mut readings = vec![3, 1, 3, 3, 2];
    readings.dedup();
    println!("{readings:?}");
}
