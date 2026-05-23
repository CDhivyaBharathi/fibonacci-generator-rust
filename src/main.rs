use std::io;

fn main() {

    println!("Generating the nth Fibonnaci Number.");
    println!("Enter n:");

    let mut n = String::new();

    io::stdin()
        .read_line(&mut n)
        .expect("Failed to read input");

    let mut x1 = 1;
    let mut x2 = 1;
    
    println!("{x1}");
    
    
    let n: u32 = n.trim().parse().expect("Input is not a number.");

    for number in 1..n{
        println!("{x2}");
        x1 = x2;
        x2 = x2 + x1;
    }
}
