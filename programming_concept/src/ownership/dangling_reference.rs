fn main() {
    // let reference_to_nothing = dangle(); // so we could be referencing to a memory that is no longer in use/ freed.

    let nodangle = no_dangle();

    println!("The value of no dangle is {}", nodangle);
}

// fn dangle() -> &String {
//     let s = String::from("hello"); // create and s is valid 
    
//     &s // returning a reference to s
// } // s is deallocated (out of scope)

// simple fix is to move the ownership
fn no_dangle() -> String {
    let s = String::from("hello");

    s
}