//enums
/*
enum Color {
    Red,
    Blue,
    Green,
} */
#[derive(Debug)]
enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
}
impl Shape {
    fn cir(r: f64) -> Self {
        return Self::Circle(r);
    }
    fn rec(l: f64, b: f64) -> Self {
        return Self::Rectangle(l, b);
    }
    fn area(&self) {
        match self {
            Self::Circle(r) => println!("area cir {}", r * r * (3.14)),
            Self::Rectangle(l, b) => println!("area rect {}", l * b),
        }
    }
}
fn main() {
    // enums
    let a = Shape::cir(3.0);
    let b = Shape::rec(2.0, 5.0);
    println!("{:?}", a);
    println!("{:?}", b);
    a.area();
    b.area();
    //let v = Color::Red;
    // match v {
    //     Color::Blue => println!("blue"),
    //     Color::Red => println!("Red"),
    //     Color::Green => println!("Green"),
    //     _ => println!("idk"),
    // }
}
