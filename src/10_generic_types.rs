//generic types

use std::fmt::Display;

fn og<T: Display>(data: T) {
    //t is a generic type means can be of any type
    println!("{}", data);
}

fn main() {
    let a = 60;
    let b = true;
    let c = String::from("ahhaahahah");
    og(a);
    og(b);
    og(c);
}
