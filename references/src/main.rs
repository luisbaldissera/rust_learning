fn main() {
    let s1 = String::from("hello");
    // pass reference to s1, so s1 value is still owned by s1
    let len = calculate_length(&s1);
    println!("The length of '{s1}' is {len}.");

    // Create string, s2 owns the value and can be mutated
    let mut s2 = String::from("hello");
    // Borrow a mutable reference of s2 (&mut)
    mutate_string(&mut s2);

    // There can be at most one mutable reference to a value
    let mut s = String::from("hello");
    {
        let _r1 = &mut s;
        // if we try to assign other mutable reference in this scope, it shows an error.
    } // r1 goes out of scope
    let _r2 = &mut s;

    // There can't be a mutable reference if there is already an immutable reference to the value
    let mut hi = String::from("hi");
    let rhi = &hi;
    // follow would fail
    // let mhi = &mut hi;
}

// Expect reference to String. This means this parameter won't take ownership over the value.
fn calculate_length(s: &String) -> usize {
    s.len()
}

// Expect mutable reference to String. This means the parameter won't take ownership over the value
// and can mutate it.
fn mutate_string(s: &mut String) {
    s.push_str(", world");
}
