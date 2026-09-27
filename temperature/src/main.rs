use std::io;

fn main() {
    println!("Insert tempareture in °F:");
    let mut fahrenheit = String::new();
    io::stdin()
        .read_line(&mut fahrenheit)
        .expect("Error reading line");
    let fahrenheit: f32 = fahrenheit.trim().parse().expect("Error parsing float");
    let celcius = to_celcius(fahrenheit);
    println!("Templerature in celcius: {celcius}");
    println!("Insert tempareture in °C:");
    let mut celcius = String::new();
    io::stdin()
        .read_line(&mut celcius)
        .expect("Error reading line");
    let celcius = celcius.trim().parse().expect("Error parsing float");
    let fahrenheit = to_fahrenheit(celcius);
    println!("Templerature in Fahrenheit: {fahrenheit}");
}

fn to_celcius(fh: f32) -> f32 {
    let frac = 5.0 / 9.0;
    frac * (fh - 32.0)
}

fn to_fahrenheit(c: f32) -> f32 {
    let frac = 9.0 / 5.0;
    (c * frac) + 32.0
}
