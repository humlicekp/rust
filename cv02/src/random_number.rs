// I am learning Rust from scratch

use std::io;


// create a function that doesnt return anything and doesnt have any arguments 

pub fn guess_random_number() {

    let number: u8 = rand::random();


    println!("Welcome to the number game!");

    loop{

        let mut guess = String::new();

        io::stdin()
        .read_line(&mut guess);

        let guess: u8 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number!");
                continue;
            }
        };


        if guess < number {
            println!("Wrong, try guessing higher!");
        } else if guess > number {
            println!("Wrong, try guessing lower!");
        } else {
            println!("The number was indeed {}", number);
            break;
        }
    }



}