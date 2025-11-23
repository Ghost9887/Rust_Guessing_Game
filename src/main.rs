//GUESSING GAME:
//  GENERATEA A RANDOM NUMBER (1 - 100)
//  USER INPUTS A NUMBER
//  PROGRAM CHECKS IF ITS CORRECT
//  IF NOT TELLS THE USER HIGHER OR LOWER
//  IF YES PRINT CORRECT AND BREAKS

//std lib has input support
use std::io;

use rand::Rng;

use std::cmp::Ordering;

//entry point to the program (like C)
fn main() {
    println!("Guess the number!");

    //generate the random number for the user to guess
    let secret_number = rand::rng().random_range(1..=100);

    //loop until broken
    loop {

        println!("Please input your guess.");

        //values are immutable by default unless we add the mut keyword
        //String::new() creates a new instance of a string type
        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        //we can create variables with the same name they will overshadow the previously declared one
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small"),
            Ordering::Greater => println!("Too big"),
            Ordering::Equal => { 
                println!("You win!");
                break;
            }
        }
    }
}
