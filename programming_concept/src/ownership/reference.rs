/*
Until now we have learn to borrow the ownership to use the value enclosed by the variable.
Instead we can use a reference pointer to access the data stored at that address.
*/

fn main() {
    let s1 = String::from("hello");

    let len = calculate_string(&s1); // instead of transferring the ownership we use pointer as param

    println!("The length of '{}' is {}.", s1, len);
}

fn calculate_string(s: &String) -> usize {
    s.len() // get the data content of the given memeory address and process it.
}