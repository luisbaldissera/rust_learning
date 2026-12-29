use rand::Rng;
use std::cmp::Ordering;
use std::io;
use std::num::ParseIntError;
use std::str::FromStr;

struct Guess {
    value: i32,
}

impl Guess {
    pub fn new(value: i32) -> Self {
        if value < 1 || value > 100 {
            panic!("Guess value must be between 1 and 100");
        }
        Self { value }
    }

    pub fn value(&self) -> i32 {
        self.value
    }
}

#[derive(Debug)]
struct GuessParseErr;
impl FromStr for Guess {
    type Err = GuessParseErr;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Guess::new(s.parse()?))
    }
}

impl From<ParseIntError> for GuessParseErr {
    fn from(_value: ParseIntError) -> Self {
        GuessParseErr {}
    }
}

fn main() {
    println!("Guess a number!");
    let secret_number = rand::thread_rng().gen_range(1..=100);
    loop {
        println!("Please input your guess");
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");
        let guess: Guess = match guess.trim().parse() {
            Ok(num) => num,
            Err(err) => {
                println!("Error: {err:?}");
                continue;
            }
        };
        match guess.value().cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
