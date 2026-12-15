fn main() {
    let user1 = build_user("someuser", "someuser@email.com");
    let user2 = User {
        email: String::from("anotheremail@email.com"),
        ..user1
    };
    let black = Color(0, 0, 0);
    let origin = Point3D(0, 0, 0);
    let Point3D(x, y, z) = origin;
    let subject = AlwaysEqual;
}

struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

struct Color(i32, i32, i32);
struct Point3D(i32, i32, i32);

struct AlwaysEqual;

fn build_user(username: &str, email: &str) -> User {
    User {
        active: true,
        username: String::from(username),
        email: String::from(email),
        sign_in_count: 1,
    }
}
