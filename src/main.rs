fn main() {
    println!("Hello, world!");

    another_function();
    print_num(20);

    // expression
    let x = {
        let y = 5;
        y + 10
    };

    println!("The value of x is: {}", x);

    // function that returns a value
    println!("The value returned from ten() is: {}", ten());
}

// function without any parameters
fn another_function() {
    println!("This is another function.");
}

// function with parameters
fn print_num(x: u32) {
    println!("The number is: {}", x);
}

fn ten() -> u32 {
    10
}
