enum Light {
    Red,
    Amber,
    Green,
}

fn action(light: Light) -> &'static str {
    match light {
        Light::Green => "go",
        _ => "stop",
    }
}

fn main() {
    println!("{} {}", action(Light::Amber), action(Light::Green));
}
