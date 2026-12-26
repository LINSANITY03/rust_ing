/*
Programming memory management 
1. Garbage memory - regularly looks for no-longer-used memory as the program runs. e.g. python
2. Explicity allocate and free the memory. e.g. C
3. Ownership with a set of rules that the compiler checks. e.g. Rust

Rules:
1. Each value in Rust has an Owner.
2. There can be only one owner at a time.
3. When the owner goes out of scope, the value will be dropped.
*/

fn main(){
    let s = "hello"; // inside a scope, its valid and its literal.

    let mut s = String::from("hello"); // request a memory its needs
    s.push_str(", world!");

    println!("{}", s);

    let s2 = s; // ownership for string hello changed from s to s2, hence s is no longer valid

    println!("{}", s2);

    let mut word = String::from("hello");
    word = String::from("ahoy"); // heap data for hello will be invalid and out of scope

    println!("{}", word);

    // interacting with clone
    let s1 = String::from("hello");
    let s2 = s1.clone();

    println!("s1 = {}, s2 = {}", s1, s2);
    // we can get the pointer value of the string that is stored in the stack by using &
    println!("Memory address of s1: {:p} and s2: {:p}\n", s1.as_ptr(), s2.as_ptr()); // shows that its a different copy with its own address

    let x = 5;
    let y = x;
    // since the value belong to stack and size are known at compile time,
    // rust makes the copies of actual value valid.
    // Anthing that belong to stack follow this properties.
    println!("x = {:p}, y = {:p}", &x, &y);
} // scope for s is finished and calls function drop, s is no longer valid.