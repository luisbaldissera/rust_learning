use crate::{
    Coin::{Dime, Nickel, Penny, Quarter},
    UsState::{Alabama, Alaska},
};

#[derive(Debug)]
enum UsState {
    Alaska,
    Alabama,
}

impl UsState {
    fn existed_in(&self, year: u16) -> bool {
        match self {
            Alabama => year >= 1819,
            Alaska => year >= 1959,
        }
    }
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

fn main() {
    let coin = Quarter(Alaska);
    let value = coin_value(coin);
    let one_more = plus_one(Some(value));
    if let Some(number) = one_more {
        println!("Result: {number}");
    } else {
        println!("None");
    }
}

fn coin_value(coin: Coin) -> i32 {
    match coin {
        Penny => 1,
        Nickel => 5,
        Dime => 10,
        Quarter(state) => 25,
    }
}

fn desc_state_quarter(coin: Coin) -> Option<String> {
    let Quarter(state) = coin else {
        return None;
    };
    if state.existed_in(1900) {
        Some(String::from("Old coin"))
    } else {
        Some(String::from("Not so old"))
    }
}

fn plus_one(num: Option<i32>) -> Option<i32> {
    match num {
        None => None,
        Some(x) => Some(x + 1),
    }
}
