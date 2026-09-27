fn main() {
    println!("Insert N:");
    let mut n = String::new();
    std::io::stdin()
        .read_line(&mut n)
        .expect("Error reading Line");
    let n = n.trim().parse().expect("Error parsing");
    let f = fib(n);
    println!("Fib({n}) = {f}");
}

fn fib(n: u64) -> u64 {
    let mut a = 1;
    let mut b = 1;
    let mut res = 0;
    for _ in 1..n {
        res = a + b;
        a = b;
        b = res;
    }
    res
}
