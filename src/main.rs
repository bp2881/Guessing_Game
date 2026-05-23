use std::io;
use rand::RngExt;
use std::cmp::Ordering;
use colored::*;

fn main() {

    loop {
        println!("Enter your guess");
        let mut guess = String::new();
        let num = rand::rng().random_range(1..=10);

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to Read the Line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("{}", "Please Enter a Number.".red());
                continue;
            }
        };

        match guess.cmp(&num) {
            Ordering::Equal => {
                println!("{}", "You Won!".green());
                break;
            },
            Ordering::Greater => println!("{}", "Overshot!".purple()),
            Ordering::Less => println!("{}", "Undershot!".yellow()),
        }

        println!("Guess: {} & num: {}", guess, num);
    }
}
