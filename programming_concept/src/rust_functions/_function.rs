fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("The measurement is: {value}{unit_label}");
}

/*
    Function with a return value.
    usually return the value of final expression but can be used with return for early return
 */
fn five() -> i32 {
    // return 6;
    5 // since return early does not reach the code
}

fn plus_one(x: i32) -> i32 {
    x + 1
}

fn main() {
    let y = {
        let x = 3; // it is a statement and has a semicolon and does not return a value.
        x + 1 // is a expression as does not contain a semicolon at the end and return a value.
    };

    // println!("The value of y is: {}", y);

    // print_labeled_measurement(5, 'h');

    let x = five();

    // println!("The value of x is: {}", x);

    let c = plus_one(1);

    // println!("The value of c is: {}", c);

    let number = 3;

    if number < 5 {
        println!("condition was true");
    } else {
        println!("condition was false");
    }

    if number != 0 {
        println!("number was something other than zero");
    }

    // multiple conditions

    if number % 4 == 0 {
        println!("number is divisible by 4");
    } else if number % 3 == 0 {
        println!("number is divisible by 3");
    } else if number % 2 == 0 {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 4, 3, or 2");
    }

    // condition value assign
    let condition = true;
    let n = if condition { 5 } else { 6 }; // the value for either condition should be same datatype
    println!("Value of n is: {}", n);

    // loops with condition
    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };

    println!("The result is {}", result);

    // nested loop with specifying loop label 
    let mut count = 0;
    'counting_up: loop {
        println!("count = {}", count);
        let mut remaining = 10;

        loop {
            println!("remaining = {}", remaining);
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {}\n", count);

    // using a while loop with a condition
    let mut number = 3;

    while number != 0 {
        println!("{}", number);

        number -= 1;
    }

    println!("LIFTOFF!!!\n");

    // using while loop over a collection

    let a = [10, 20, 30, 40, 50];

    let start = Instant::now();
    let mut index = 0;

    // its error prone because of hardcoding, more runtime for conditional checks
    while index < 5 {
        println!("the value is: {}", a[index]);

        index += 1;
    }

    let duration_while = start.elapsed();

    // using each element for loop

    let start = Instant::now();

    for element in a {
        println!("the value is: {}", element);
    }

    let duration_for = start.elapsed();

    println!("While loop execution time: {:?}", duration_while);
    println!("For loop execution time: {:?}", duration_for);
    println!("\n");

    // this process has no index bugs.
    // no runtime condition checking.
    // can change range, easily only one place.
    // easier to understand than while loop.

    let start = Instant::now();

    for number in (1..10).rev() {
        println!("{}", number);
    }

    let duration_countdown = start.elapsed();
    println!("countdown loop execution time: {:?}", duration_countdown);
}