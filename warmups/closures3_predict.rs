fn main() {
    let name = String::from("Ferris");
    let greet = move || format!("Hi, {name}");
    println!("{}", greet());
    println!("{name}");
}
