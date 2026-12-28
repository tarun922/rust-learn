// struct
//
struct Name1 {
    n: String,
    age: u8,
}
// advance
impl Name1 {
    // now here we can make associative  functions and methods
    fn new(n: String, age: u8) -> Self {
        // associative  function
        return Self { n: n, age: age };
    }
    fn update_age(&mut self, age: u8) {
        //method
        self.age = age;
    }
    fn update_name(&mut self, n: String) {
        //method
        self.n = n;
    }
}
fn main() {
    // basic
    let n1: Name1 = Name1 {
        n: String::from("human"),
        age: 20,
    };
    // another way
    let mut n2 = Name1::new(String::from("human2"), 10);
    println!("name = {} , age =  {}", n1.n, n1.age);
    println!("name = {} , age =  {}", n2.n, n2.age);
    n2.update_age(60);
    n2.update_name(String::from("muhehe"));
    println!("name = {} , age =  {}", n2.n, n2.age);
}
