use std::cmp::Ordering; // enum
use std::io;

use rand::prelude::*;

fn main(){
    println!("Guess the number!");

    let secret_number = rand::rng().random_range(1..=100); // start..=end

    loop {
        println!("Please input your guess.");

        // variable are immutable by default
        // :: indicates new is an associated function of the String type.
        let mut guess = String::new(); // currently returns a empty string

        io::stdin() // we can stdin function from the io module
            .read_line(&mut guess) // read_line is a std method to get input from the user
            // &mut guess args to tell the read_line function where to store the user input in.
            // & is a reference, to let access without needing to copy that data into memory multiple times.
            // reference variable are immutable by default as well.
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        // : annotate the variable's type.
        // parse converts a string to another type returns a result<u32, ParseIntError>
        // trim eliminates empty space, \n \r

        println!("You guessed: {}", guess);

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win");
                break;
            }
        }
    }
}