mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
        fn seat_at_table() {}
    }
    mod serving {
        fn take_order() {}
        fn serve_order() {}
        fn take_payment() {}
    }
}

fn deliver_order() {}

mod back_of_house {

    pub enum Appetizer {
        Soup,
        Salad,
    }

    pub struct Breakfast {
        pub toast: String,
        seasonal_fruit: String,
    }

    impl Breakfast {
        pub fn summer(toast: &str) -> Self {
            Self {
                toast: String::from(toast),
                seasonal_fruit: String::from("peaches"),
            }
        }
    }

    fn fix_incorrect_order() {
        cook_order();
        super::deliver_order();
    }
    fn cook_order() {}
}

mod customer {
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
}
