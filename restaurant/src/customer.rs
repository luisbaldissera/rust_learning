// Renaming with 'as'
use crate::back_of_house as boh;

// Re-exporting with 'pub use' -> customer::hosting now works
pub use crate::front_of_house::hosting;

pub fn eat_at_restaurant() {
    // Absolute path
    // crate::front_of_house::hosting::add_to_waitlist();

    // Relative path
    // front_of_house::hosting::add_to_waitlist();

    // use
    hosting::add_to_waitlist();

    let mut meal = boh::Breakfast::summer("Rye");
    meal.toast = String::from("Wheat");
    println!("I would like a {} toast please.", meal.toast);

    // this does not compile because seasonal_fruit is private
    // meal.seasonal_fruit = String::from("bananas");

    let order1 = boh::Appetizer::Soup;
    let order2 = boh::Appetizer::Salad;
}
