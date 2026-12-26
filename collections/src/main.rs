fn main() {
    vectors_basic();
    spreadsheet();
}

#[derive(Debug)]
enum SpreadsheetCell {
    Int(i32),
    Float(f64),
    Text(String),
}

fn spreadsheet() {
    let row = vec![
        SpreadsheetCell::Int(23),
        SpreadsheetCell::Float(3.2),
        SpreadsheetCell::Text(String::from("Name")),
        SpreadsheetCell::Text(String::from("LastName")),
    ];
    println!("Row: {row:?}");
}

fn vectors_basic() {
    // let v: Vec<i32> = Vec::new();
    let mut v = vec![1, 2, 3];
    v.push(4);
    v.push(5);
    println!("Vector: {v:?}");
    let third = &v[2];
    println!("Third: {third}");
    let second = v.get(1);
    match second {
        Some(val) => println!("Second: {val}"),
        None => println!("There is no 2nd element."),
    }
    let first = v.get(0);
    if let Some(val) = first {
        println!("First: {val}");
    }
    println!("Iterating vector:");
    for el in &v {
        println!("{el}");
    }
    for ptr in &mut v {
        *ptr += 100;
    }
    println!("V after +100: {v:?}");
}
