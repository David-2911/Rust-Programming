struct Person {
    name: String,
    age: u32,
}

struct Color(u8, u8, u8);

struct Rectangle {
    height: u32,
    width: u32,
}


enum Shape {
    Circle(f64),           // radius
    Rectangle { width: f64, height: f64 },
    Square(f64),           // side length
}


enum TrafficLight {
    Red,
    Yellow,
    Green,
}

fn main() {
    let mut person = Person {
        name: String::from("David"),
        age: 18,
    };

    println!("{} is {} years old", person.name, person.age);

    add_age(&mut person, 5); // mutable borrow
    println!("After birthday: {} is {} years old", person.name, person.age);

    let person2 = person; // ownership moves
    // println!("{}", person1.name); // ❌ error: person1 moved

    println!("{}", person2.name); // works

    print_person(&person2); // borrow the struct
    println!("Still valid: {}", person2.name); // ✅ works

    let red = Color(255, 0, 0);
    println!("Red = ({}, {}, {})", red.0, red.1, red.2);




    let mut rect: Rectangle = Rectangle {
        height: 10,
        width: 5,
    };  

    println!("Area of rectangle = {}", area(&rect));

    scale(&mut rect, 2);
    println!("After scaling, area = {}", area(&rect));





    let c = Shape::Circle(2.0);
    let r = Shape::Rectangle { width: 3.0, height: 4.0 };
    let s = Shape::Square(5.0);

    print_shape(c);
    print_shape(r);
    print_shape(s);





    match divide(10.0, 2.0) {
        Ok(result) => println!("Result = {}", result),
        Err(e) => println!("Error: {}", e),
    }

    match divide(5.0, 0.0) {
        Ok(result) => println!("Result = {}", result),
        Err(e) => println!("Error: {}", e),
    }


    let light = TrafficLight::Red;
    action(light);

    let light: TrafficLight = TrafficLight::Green;
    action(light);

    let light = TrafficLight::Yellow;
    action(light);


}   

fn add_age(p: &mut Person, years: u32) {
    p.age += years;
}

fn print_person(p: &Person) {
    println!("{} is {} years old", p.name, p.age);
}

fn area(rect: &Rectangle) -> u32 {
    rect.height * rect.width
}

fn scale(rect: &mut Rectangle, factor: u32) {
    rect.height *= factor;
    rect.width *= factor;
    
}



fn print_shape(shape: Shape) {
    match shape {
        Shape::Circle(radius) => println!("Circle with radius {}", radius),
        Shape::Rectangle { width, height } => println!("Rectangle {} x {}", width, height),
        Shape::Square(side) => println!("Square with side {}", side),
    }
}


fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("Cannot divide by zero"))
    } else {
        Ok(a / b)
    }
}

fn action(traffic_light: TrafficLight) {
    match traffic_light {
        TrafficLight::Red => println!("Stop"),
        TrafficLight::Yellow => println!("Slow down"),
        TrafficLight::Green => println!("Go"),
    }
}