async fn greet() {
    println!("hello from async");
}

fn main() {
    let future = greet();
    println!("made a future");
    drop(future);
    println!("done");
}
