fn main() {
    match "42x".parse::<i32>() {
        Ok(number) => println!("number {number}"),
        Err(_) => println!("not a number"),
    }
}
