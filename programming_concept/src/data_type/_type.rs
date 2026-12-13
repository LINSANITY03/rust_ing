use std::io;

fn main(){
    let x: u8 = 255;
    println!("The number is: {}", x);

    let dec: f32 = 98_222.0;
    println!("The decimal number is: {}", dec);

    let remainder = 43 % 5;
    println!("The remainder number is: {}", remainder);

    let _f: bool = false;

    let z: char = 'Z';
    println!("The char is: {}", z);

    let heart_eyed_cat = '😻';
    println!("{}", heart_eyed_cat);

    // compound type

    // tuple
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    let (x, y, z) = tup;
    println!("The value of tuple is: {}{}{}", x, y, z);
    println!("The value of tuple is: {}{}{}", tup.0, tup.1, tup.2);

    // array
    let a: [i32; 5] = [1, 2, 3, 4, 5]; // explict notate type inside a array
    println!("The value of array: {}", a[0]);
    
    let b = [3; 5];
    println!("The value of array: {},{},{},{},{}", b[0], b[1], b[2], b[3], b[4]);

    let example1 = [1, 2, 3, 4, 5];

    println!("Please enter an array index");

    let mut index = String::new();

    io::stdin()
        .read_line(&mut index)
        .expect("Failed to read line");

    let index: usize = index
        .trim()
        .parse()
        .expect("Index entered was not a number");

    let element = example1[index];
    
    println!("The value of the element at index {} is: {}", index, element);
}