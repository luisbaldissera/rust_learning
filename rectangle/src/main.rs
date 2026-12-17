#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let width = 10;
    let height = 20;
    let a = area(width, height);
    println!("Area: {a}");

    let rect = (5, 3);
    println!("Area: {}", area_tuple(rect));

    let r = Rectangle {
        width: 30,
        height: 20,
    };
    println!("Area {}", area_rect(&r));
    println!("r = {r:?}");
    println!("r = {r:#?}");
    dbg!(r);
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
