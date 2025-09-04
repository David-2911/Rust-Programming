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