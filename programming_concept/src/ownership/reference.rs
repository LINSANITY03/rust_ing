/*
Until now we have learn to borrow the ownership to use the value enclosed by the variable.
Instead we can use a reference pointer to access the data stored at that address.
*/

fn main() {
    let mut s1 = String::from("hello");

    /*
    let r1 = &mut s1;
    let r2 = &mut s1;
    
    println!("{r1}, {r2}");
    
    This will result in error as it we cannot have multiple mutable reference to a value at one point in a same scope and
    helps to prevent data race. 
    we cannot also have a mutable reference while there is an immutable reference to the same value.
    */

    change(&mut s1); // the value can only be reference one for instant.
    
    let len = calculate_string(&s1); // instead of transferring the ownership we use pointer as param
    
    println!("The length of '{}' is {}.", s1, len);
}

fn calculate_string(s: &String) -> usize {
    s.len() // get the data content of the given memeory address and process it.
    // but any changes to s won't compile because we dont own it and we are simply referencing.
}

// to make a change to the reference variable we need to state as mutable
fn change(some_string: &mut String) {
    some_string.push_str(", world");
}