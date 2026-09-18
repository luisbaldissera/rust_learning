use std::io;

fn main() {
    let mut number = String::new();
    println!("Insert a number");
    io::stdin()
        .read_line(&mut number)
        .expect("Failed to read line");
    let number: u16 = number.trim().parse().expect("Failed to parse number");
    if number < 5 {
        println!("condition was true");
    } else {
        println!("condition was false");
    }

    if number % 4 == 0 {
        println!("number divisible by 4");
    } else if number % 3 == 0 {
        println!("number divisible by 3");
    } else if number % 2 == 0 {
        println!("number divisible by 2");
    }

    let bonus = if number > 40 { 20 } else { 10 };
    println!("bonus is {bonus}");
}
