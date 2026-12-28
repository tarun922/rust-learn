//result enum
// Result<T,E>{
//      OK(T),
//      Err(E)
// }

fn main() {
    match div(3.0, 0.0) {
        Ok(data) => println!("{}", data),
        Err(e) => println!("{}", e),
        // _ => println!("somthing went wrong "),
    }
    match div(3.0, 2.0) {
        Ok(data) => println!("{}", data),
        Err(e) => println!("{}", e),
        // _ => println!("somthing went wrong "),
    }
}

fn div(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        return Err(String::from("cannot divide by zero "));
    } else {
        return Ok(a / b);
    }
}
