fn main() {
    println!("Hello, world!");
    another_function(five());
    measure(plus_one(five()), 'h');
}

fn five() -> i32 {
    5
}

fn plus_one(x: i32) -> i32 {
    x + 1
}

fn another_function(x: i32) {
    println!("Another function: x = {y}")
}

fn measure(v: i32, u: char) {
    println!("Measurement: {v}{u}");
}
