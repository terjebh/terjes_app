use std::io;
use std::env;

fn main() {
    println!("Velkommen til mitt program");
     
      println!("Skriv navnet ditt:");

    let mut input = String::new(); // Create a mutable String to store the input

    io::stdin()
        .read_line(&mut input) // Read a line from stdin into the 'input' string
        .expect("Failed to read line"); // Handle potential errors during reading

    println!("Hello, {}!", input.trim()); // Print the input, trimming the trailing newline

 let args: Vec<String> = env::args().collect(); // Collect command-line arguments into a vector of strings

    if args.len() > 1 {
        println!("The first argument is: {}", args[1]); // Access arguments by index
    } else {
        println!("No arguments provided.");
    }

}


