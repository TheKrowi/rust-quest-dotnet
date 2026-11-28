use std::collections::HashMap;

fn main() {
    let mut stock = HashMap::new();
    stock.insert("crab", 1);
    stock.insert("crab", 5);
    *stock.entry("crab").or_insert(0) += 1;
    println!("{}", stock["crab"]);
}
