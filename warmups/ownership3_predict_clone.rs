fn main() {
    let mut names = vec![String::from("Ada")];
    let copy = names.clone();
    names.push(String::from("Linus"));
    println!("{} {}", names.len(), copy.len());
}
