#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }

    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn width(&self) -> bool {
        self.width > 0
    }

    fn height(&self) -> bool {
        self.height > 0
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.height >= other.height && self.width >= other.width
    }
}

fn main() {
    let width = 10;
    let height = 20;
    let a = area(width, height);
    println!("Area (parameters): {a}");

    let rect = (5, 3);
    println!("Area (tuple): {}", area_tuple(rect));

    let r = Rectangle {
        width: 30,
        height: 20,
    };
    println!("Area (struct) {}", area_rect(&r));
    println!("r = {r:?}");
    println!("r = {r:#?}");
    dbg!(&r);
    println!("Area (method) {}", r.area());
    if r.width() {
        println!("Positive width.");
    }
    if r.height() {
        println!("Positive height.");
    }
    let s = Rectangle::square(10);
    println!("Square area {}", s.area());
}

fn area(w: u32, h: u32) -> u32 {
    w * h
}

fn area_tuple(dim: (u32, u32)) -> u32 {
    area(dim.0, dim.1)
}

fn area_rect(r: &Rectangle) -> u32 {
    area(r.width, r.height)
}
