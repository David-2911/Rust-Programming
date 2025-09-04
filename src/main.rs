fn main() {
    println!("Hello, world!");

    let x: i32 = 5; 
    println!("x = {}", x);

    let mut y: i32 = 10; 
    println!("y = {}", y);
    y = 20;
    println!("y = {}", y);

    let name = "David";

    let mut age: i32 = 30;
    println!("{} is {} years old.", name, age); 
    age =  32;
    println!("{} is now {} years old.", name, age); 

    let height: f32 = 5.10; 
    println!("Height = {} feet", height);


    let age = 18;

    // assign based on condition
    let message = if age < 18 {
        "You are underage"
    } else if age == 18 {
        "You just became an adult"
    } else {
        "You are an adult"
    };

    println!("{}", message);

    let number = 7;
    let sign = if number % 2 == 0 { 
        "Positive" 
    } else if number % 2 != 0 {
        "Negative" 
    } else { 
        "Zero" 
    };

    println!("The number is {}", sign);

    // While True loop in Python
    let mut counter = 0;

    loop {
        counter += 1;
        println!("Counter = {}", counter);

        if counter == 5 {
            break; // exit the loop
        }
    }

    // While loop in Python
    let mut number = 3;

    while number != 0 {
        println!("{}!", number);
        number -= 1;
    }

    println!("Liftoff!");


    // For loop in Python   
    for num in 1..4 {
        println!("num = {}", num);    // 1..4 → range from 1 up to but not including 4.
    }

    for num in (1..4).rev() {    // 1..=4 → includes 4.
        println!("rev = {}", num);    // .rev() → reverses the iterator.
    }

    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2; // returns value
        }
    };

    println!("The result is {}", result);


    for i in 1..=10 {
        print!("{} ", i);
    }
    
    let mut count = 5;

    while count != 0 {
        print!("{} ", count);
        count -= 1;
    }
    println!("Blastoff!");

    let mut count = 0;
    let result = loop {
        count += 1;
        if count == 7 {
            break count;
        }
    };
    println!("{}", result);

    let sum: i32 = add(5, 10);
    println!("5 + 10 = {}", sum);


    let (area, perimeter) = rectangle(5, 3);
    println!("Area = {}, Perimeter = {}", area, perimeter);


    let sq = square(4);
    println!("Square of 4 is {}", sq);

    let description = describe_number(-3);
    println!("-3 is a {}", description);

}

fn add(x: i32, y: i32) -> i32 {
    x + y  // last expression, no semicolon = return value
}

fn rectangle(length: i32, width: i32) -> (i32, i32) {
    let area = length * width;
    let perimeter = 2 * (length + width);
    (area, perimeter)
}

fn square(a:i32) -> i32 {
    a * a
}

fn describe_number(n: i32) -> &'static str {
    if n < 0 {
        "Negative"
    } else if n == 0 {
        "Zero"
    } else {
        "Positive"
    }
}