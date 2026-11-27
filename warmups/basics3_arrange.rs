fn main() {
    // arrange:start
    let reading = "C:20";
    let (unit, value) = reading.split_once(':').unwrap();
    let celsius: f64 = value.parse().unwrap();
    let fahrenheit = celsius * 9.0 / 5.0 + 32.0;
    println!("{unit}:{celsius} is {fahrenheit:.1}°F");
    // arrange:end
}
