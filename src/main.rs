//GUESSING GAME:
//  GENERATEA A RANDOM NUMBER (1 - 100)
//  USER INPUTS A NUMBER
//  PROGRAM CHECKS IF ITS CORRECT
//  IF NOT TELLS THE USER HIGHER OR LOWER
//  IF YES PRINT CORRECT AND BREAKS
//  USER HAS 8 GUESSES

//std lib has input support
use std::io;

use rand::Rng;

//entry point to the program (like C)
fn main() {
    println!("Guess the number!");

    //generate the random number for the user to guess
    let secret_number = rand::rng().random_range(1..=100);

    println!("The secret number is: {secret_number}");

    println!("Please input your guess.");

    //values are immutable by default unless we add the mut keyword
    //String::new() creates a new instance of a string type
    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    println!("You guesses: {guess}");



}
