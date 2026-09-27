fn main() {
    let nths = [
        "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth",
        "tenth", "eleventh", "twelfth",
    ];
    let gifts = [
        "a patridge in a peer tree",
        "Two turtle doves",
        "Three French hens",
        "Four caling birds",
        "Five golden rings",
        "Six geese a-laying",
        "Seven swans a-swimming",
        "Eight moids a-milking",
        "Nine ladies dancing",
        "Ten lords a-leaping",
        "Eleven pipers piping",
        "Twelve drummers drumming",
    ];
    println!("The Twelve Days of Christmas");
    for day in 0..12 {
        let nth = nths[day];
        println!();
        println!("On the {nth} day of Chrismas");
        println!("my true love sent to me");
        let gs = &gifts[0..day + 1];
        let mut rev_iter = gs.iter().rev().peekable();
        let mut first = true;
        while let Some(gift) = rev_iter.next() {
            if rev_iter.peek().is_none() && !first {
                print!("And ");
            }
            print!("{gift}");
            if rev_iter.peek().is_none() {
                println!(".");
            } else {
                println!(",");
            }
            first = false;
        }
    }
}

// The Twelve Days of Christmas
//
// On the first day of Christmas
// my true love sent to me
// a partridge in a pear tree.
//
// On the second day of Christmas,
// my true love sent to me
// Two turtle doves,
// and a partridge in a pear tree.
//
// On the third day of Christmas,
// my true love sent to me
// Three French hens,
// Two turtle doves,
// And a partridge in a pear tree.
//
// On the fourth day of Christmas,
// my true love sent to me
// Four calling birds,
// Three French hens,
// Two turtle doves,
// And a partridge in a pear tree.
//
// On the fifth day of Christmas,
// my true love sent to me
// Five golden rings,
// Four calling birds,
// Three French hens,
// Two turtle doves,
// And a partridge in a pear tree.
//
// On the sixth day of Christmas,
// my true love sent to me
// Six geese a-laying,
// Five golden rings,
// Four calling birds,
// Three French hens,
// Two turtle doves,
// And a partridge in a pear tree.
//
// On the seventh day of Christmas,
// my true love sent to me
// Seven swans a-swimming,
// Six geese a-laying,
// Five golden rings,
// Four calling birds,
// Three French hens,
// Two turtle doves,
// And a partridge in a pear tree.
//
// On the eighth day of Christmas,
// my true love sent to me
// Eight maids a-milking,
// Seven swans a-swimming,
// Six geese a-laying,
// Five golden rings,
// Four calling birds,
// Three French hens,
// Two turtle doves,
// And a partridge in a pear tree.
//
// On the ninth day of Christmas,
// my true love sent to me
// Nine ladies dancing,
// Eight maids a-milking,
// Seven swans a-swimming,
// Six geese a-laying,
// Five golden rings,
// Four calling birds,
// Three French hens,
// Two turtle doves,
// And a partridge in a pear tree.
//
// On the tenth day of Christmas,
// my true love sent to me
// Ten lords a-leaping,
// Nine ladies dancing,
// Eight maids a-milking,
// Seven swans a-swimming,
// Six geese a-laying,
// Five golden rings,
// Four calling birds,
// Three French hens,
// Two turtle doves,
// And a partridge in a pear tree.
//
// On the eleventh day of Christmas,
// my true love sent to me
// Eleven pipers piping,
// Ten lords a-leaping,
// Nine ladies dancing,
// Eight maids a-milking,
// Seven swans a-swimming,
// Six geese a-laying,
// Five golden rings,
// Four calling birds,
// Three French hens,
// Two turtle doves,
// And a partridge in a pear tree.
//
// On the twelfth day of Christmas,
// my true love sent to me
// Twelve drummers drumming,
// Eleven pipers piping,
// Ten lords a-leaping,
// Nine ladies dancing,
// Eight maids a-milking,
// Seven swans a-swimming,
// Six geese a-laying,
// Five golden rings,
// Four calling birds,
// Three French hens,
// Two turtle doves,
// And a partridge in a pear tree!
