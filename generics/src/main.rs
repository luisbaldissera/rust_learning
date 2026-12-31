use std::fmt::Display;

use crate::aggregator::{SocialPost, Summary};

mod aggregator;

struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

impl Point<f64> {
    fn distance_from_origin(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

struct Pair<T> {
    x: T,
    y: T,
}

impl<T> Pair<T> {
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T> Pair<T>
where
    T: Display + PartialOrd,
{
    fn cmp_display(&self) {
        if self.x >= self.y {
            println!("x won: {}", self.x);
        } else {
            println!("y won: {}", self.y);
        }
    }
}

fn main() {
    let list_i32 = vec![1, 4, 32, 43, 23, 12];
    let largest_i32 = largest(&list_i32);
    let list_char = vec!['w', 'r', 'a'];
    let largest_char = largest(&list_char);
    let _point_i32 = Point { x: 32, y: 12 };
    let point_f64 = Point { x: 3.2, y: 1.2 };
    let _distance = point_f64.distance_from_origin();

    println!("The largest number is {largest_i32}");
    println!("The largest char is {largest_char}");

    let post = return_summary();
    println!("Post: {}", post.summarize());
    notify(&post);
}

fn return_summary() -> impl Summary + Display {
    SocialPost {
        username: "horse_ebooks".to_string(),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        repost: false,
    }
}

// fn notify<T: Summary>(item: &T) {
fn notify(item: &(impl Summary + Display)) {
    println!("Notification: {}", item.summarize());
}

// where clause
fn some_function<T, U>(t: &T, u: &U)
where
    T: Clone,
    U: Display,
{
}

fn largest<T: std::cmp::PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}
