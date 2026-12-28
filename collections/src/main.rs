mod piglatin;
mod statistic;

use std::collections::HashMap;

use crate::statistic::Statistic;

fn main() {
    vectors_basic();
    spreadsheet();
    strings();
    hashmaps();
    statistic_assesment();
}

fn statistic_assesment() {
    println!("Assesment statistic:");
    let empty: Vec<i32> = Vec::new();
    println!("empty = {:?}", Statistic::from(&empty));
    let odd = vec![1, 2, 3, 4, 5];
    println!("odd = {:?}", Statistic::from(&odd));
    let even = vec![10, 20, 30, 40];
    println!("even = {:?}", Statistic::from(&even));
    let unsorted = vec![4, 2, 3, 1];
    println!("unsorted = {:?}", Statistic::from(&unsorted));
}

fn hashmaps() {
    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    let team_name = String::from("Blue");

    let score = scores.get(&team_name).copied().unwrap_or(0);
    println!("scores: {scores:?}");
    for (key, val) in &scores {
        println!("{key}: {val}");
    }

    let mut own_hashmap = HashMap::new();
    let k1 = String::from("k1");
    let v1 = String::from("v1");
    own_hashmap.insert(k1, v1);

    scores.insert(String::from("Blue"), 20);
    println!("{scores:?}");

    scores.entry(String::from("Yellow")).or_insert(100);
    scores.entry(String::from("Red")).or_insert(100);
    println!("{scores:?}");

    let text = "hello world wonderful world";
    let mut map = HashMap::new();

    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }
    println!("word map: {map:?}");
}

#[derive(Debug)]
enum SpreadsheetCell {
    Int(i32),
    Float(f64),
    Text(String),
}

fn strings() {
    let empty = String::new();
    let s1 = "first".to_string();
    let mut s2 = String::from("second");
    s2.push_str(" ... second");
    s2.push('.');
    let s3 = s1 + &s2;
    let tic = "tic".to_string();
    let tac = "tac".to_string();
    let toe = "toe".to_string();
    let game = format!("{tic}-{tac}-{toe}");
    let hello = "Здравствуйте"; // 2-bytes per char
    println!("Cyrilic: {hello}");
    let s = &hello[0..4]; // 0..odd would fail because of the 2-byte/char
    println!("{s}");
    println!("Iterating chars:");
    for c in hello.chars() {
        println!("{c}");
    }
    println!("Bytes: {:?}", hello.as_bytes());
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
