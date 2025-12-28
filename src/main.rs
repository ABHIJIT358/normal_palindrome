use std::io;
 fn main() {
    println!("Enter a word:");

    let mut input = String::new();
    
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let input = input.trim();

    let reversed: String = input.chars().rev().collect();

    if input == reversed {
        println!("It is palindrome");

    }else {
        println!("It is not a palindrome");
    }
 }