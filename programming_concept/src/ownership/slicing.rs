/*
One caveat with this implementation is the final size of the word might change when we are evaluating this process.
Another way is tracking the starting and ending index with return type (usize, usize).

The solution for this in rust is slices.

A slice is a reference to the contigueos sequence of the elements of a string.
example:
let s = String::from("hello world");
let hello = &s[0..5] = &s[..5];
let world = &[6..11] = &[6..];
Internally, slice data structure stores the starting pos and length of slice(ending_index - starting_index)
hence for world, contains a pointer to byte index 6 with length of 5.
*/

// this way we can use this function on &str and &string
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes(); // converting string to array of bytes

    for (i, &item) in bytes.iter().enumerate() { // creating an iterator over an array
        // enumerate returns a tuple (index, reference of the variable)
        if item == b' ' {
            // return i;
            return &s[..i]
        }
    }

    // a.len()
    &s[..]
}

fn main() {
    // let mut s = String::from("hello world");

    // // creating a immutable reference to s
    // let word = first_word(&s); // we get a string slice pointing to s

    // println!("the first word is {}", word);

    // // this statement would need a mutable reference to the string s
    // s.clear(); // this empty the string, so word is no longer valid

    // -----------------------------

    // let my_string = String::from("hello world");

    // slices of String (&String)
    // let word = first_word(&my_string[..]); // works on whole
    // let word = first_word(&my_string[0..6]); // works on partial
    // let word = first_word(&my_string); // deref coericon - acts as a whole slice

    // slices of string literal (&str)
    let my_string_literal = "hello world";

    // let word = first_word(&my_string_literal[..]);
    // let word = first_word(&my_string_literal[0..6]);

    // Because string literals are string slices already,
    // this works too, without the slice syntax!
    let word = first_word(my_string_literal);

    println!("the first word is {}", word);

    let a = [1, 2, 3, 4, 5];

    let slice = &a[1..3];

    assert_eq!(slice, &[2, 3]);
}