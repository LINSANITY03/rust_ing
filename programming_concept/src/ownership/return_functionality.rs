fn main(){
    let s1 = gives_ownership(); // gives ownership from its return to s1
    println!("stack address of s1: {:p}", &s1);
    println!("memory address of s1: {:p}\n", s1.as_ptr());

    let s2 = String::from("hello"); // s2 comes into scope
    println!("stack address of s2: {:p}", &s2);
    println!("memory address of s2: {:p}\n", s2.as_ptr());

    let s3 = takes_and_gives_back(s2); // gives ownership to its s3
    println!("stack address of s3: {:p}", &s3);
    println!("memory address of s3: {:p}\n", s3.as_ptr());
}

fn gives_ownership() -> String {
    // gives_ownership will move its return value into the function that call it
    let some_string = String::from("yours"); // ownership is with some_string
    println!("stack address of some_string: {:p}", &some_string);
    println!("memory address of some_string: {:p}", some_string.as_ptr());

    some_string // returns the ownership
}

fn takes_and_gives_back(a_string: String) -> String {
    // simply returns the string hence heap memory address shall be the same as
    // incoming and outcoming parameter
    println!("stack address of some_string: {:p}", &a_string);
    println!("memory address of a_string: {:p}", a_string.as_ptr());
    a_string
}