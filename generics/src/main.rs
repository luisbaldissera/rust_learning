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
