fn main() {
    let s = String::from("hello"); // s comes into scope

    println!("Before move:");
    println!("s address: {:p}", &s);
    println!("s heap:    {:p}", s.as_ptr());

    takes_ownership(s); // s values is moved and no longer valid

    println!("After move:");
    // gets error because the content has been borrowed
    // println!("s address: {:p}", &s); 
    // println!("s heap:    {:p}", s.as_ptr());

    // s is no longer valid here.

    let x = 5; // x comes into scope

    println!("\nBefore copy:");
    println!("x address: {:p}", &x);

    makes_copy(x); // since its into stack x is still valid

    println!("\nBack in main:");
    println!("x address: {:p}", &x);
}

fn takes_ownership(some_string: String) {
    println!("\nInside takes_ownership:");
    println!("String struct: {:p}", &some_string);
    println!("Heap data:     {:p}", some_string.as_ptr());
    println!("Value: {}", some_string);

} // some_string is dropped here

fn makes_copy(some_integer: i32) {
    println!("\nInside makes_copy:");
    println!("Integer address: {:p}", &some_integer);
    println!("Value: {}", some_integer);
} // some_integer goes out of scope. Nothing special happens