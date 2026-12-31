/*
    struct are a custom data type.
    we can have multiple type associated with it.
    we dont have to rely on the order of the data to specify or access the value of an instance.
*/

struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn main() {
    let mut user1 = User {
        active: true,
        username: String::from("someusername123"),
        email: String::from("someone@example.com"),
        sign_in_count: 1,
    }; // initializing a struct
    // however for mutability entire struct need to be mut instead of indiviual properties

    // use a dot notation to access specific value
    user1.username = String::from("haha");

    println!("This is the current struct {}", user1);

    let user2 = User {
        email: string::from("another@example.com"),
        ..user1 // spread synatax which copy any remaining fields value
        // that also means we cannot use user1 after using on user2
        // spread syntax uses = operator to move the data
        // because username and email was copied
        // however sign_in_count and active are in stack hence those would be same
    };
}

fn build_user(username: String, email: String) -> User{
    User {
        active: true,
        username: username,
        email: email,
        sign_in_count: 1,
    }
}