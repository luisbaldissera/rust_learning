use std::io;

fn main() {
    let a = [1, 2, 3, 4, 5];
    println!("Please enter an array index");
    let mut index = String::new();
    io::stdin()
        .read_line(&mut index)
        .expect("Cannot read the line");
    let index: usize = index.trim().parse().expect("Cannot parse number");
    let el = a[index];
    println!("The value in index {index} is {el}");
}
