use std::fmt::Display;

fn main() {
    let string1 = String::from("abcd");
    let string2 = "xyz";

    let result = longest(string1.as_str(), string2);

    println!("The logest is {result}");

    let str1 = "qwerty";

    let excerpt = ImporantExcerpt { part: str1 };
    println!("Important: {excerpt:?}");
}

impl<'a> ImporantExcerpt<'a> {
    fn level(&self) -> i32 {
        3
    }

    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("Attention please: {announcement}");
        self.part
    }
}

#[derive(Debug)]
struct ImporantExcerpt<'a> {
    part: &'a str,
}

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn longed_with_announcement<'a, T>(ann: &T, x: &'a str, y: &'a str) -> &'a str
where
    T: Display,
{
    println!("Announcement: {ann}");

    if x.len() > y.len() { x } else { y }
}
