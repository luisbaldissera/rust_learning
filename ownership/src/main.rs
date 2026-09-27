fn main() {
    let s = String::from("hello");
    // s moves to function, because String does not implement Copy trait
    takes_ownership(s);
    // Cannot access 's' here

    let x = 5;
    // x's value is copied into function because it implements Copy trait
    makes_copy(x);
    // Can access 'x' here

    // returned string ownership is moved to s1
    let s1 = gives_ownership();
    // s2 takes ownership over its value
    let s2 = String::from("hello");
    // s2 value ownnership is moved to function parameter, and function return the ownership back to
    // s3
    let s3 = takes_and_giveback(s2);
    // s2 cannot be accessed here

    // calculate length od s1, moving the ownership of its value into the function. Then returned
    // back tuple (String, usize) values is owned back by new variable with same name 's1' and the
    // length
    let (s1, len) = calculate_length(s1);
}

fn takes_ownership(some_string: String) {
    println!("{some_string}");
}

fn makes_copy(some_integer: i32) {
    println!("{some_integer}");
}

fn gives_ownership() -> String {
    let some_string = String::from("yours");
    some_string
}

fn takes_and_giveback(s: String) -> String {
    s
}

fn calculate_length(s: String) -> (String, usize) {
    let len = s.len();
    (s, len)
}
