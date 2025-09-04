fn main() {
    println!("Intermediate Rust Concepts \n");

    let s = String::from("hello"); // s owns the string
    println!("{}", s); // works

    let s1 = String::from("hello");
    let s2 = s1; // ownership of the string moves to s2
    // println!("{}", s1); // ❌ error: s1 no longer owns the value
    println!("{}", s2); // works

    let s1 = String::from("hello");
    let s2 = s1.clone(); // deep copy
    println!("s1 = {}, s2 = {}", s1, s2); // both work


    let name: String = String::from("David");
    print_name(name.clone()); // pass a clone to keep ownership
    println!("{}", name);

    // OR //

    let name2 = String::from("David");
    print_name2(&name2);        // borrow, no move
    println!("{}", name2);   



    let age = 18;
    print_age(age);
    println!("{}", age); // ✅ works fine



    let mut greeting = String::from("Hello");
    println!("Before: {}", greeting);

    add_name(&mut greeting);
    println!("After: {}", greeting);

    print_len(&greeting);

    println!("Final greeting: {}", greeting);


    let word = String::from("RustProgramming");
    let slice = &word[0..4]; // slice of first 4 characters
    print_slice_content(slice);

    let mut list = [1,2,3,4,5,6,7];
    let slice2 = &mut list[2..5]; 
    println!("Original slice: {:?}", slice2);

    sum_slice(slice2);
    println!("Sum of slice is {}", sum_slice(slice2));



}

fn print_name(n: String) {
    println!("Name is {}", n);
}

fn print_name2(s: &String) {
    println!("Name: {}", s);
}


fn print_age(a: i32) {
    println!("Age: {}", a);
}

fn add_name(name: &mut String) {
    name.push_str(" David");
}   

fn print_len(s: &String) {
    println!("Length is {}", s.len());
}

fn print_slice_content(s: &str) {
    println!("Slice content: {}", s);
}

fn sum_slice(s: &[i32]) -> i32 {
    let mut sum = 0;
    for item in s {
        sum += item;
    }
    sum
}