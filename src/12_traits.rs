// more about traits

trait Anime {
    fn greet(&self) {
        // this will work as a blue print funcction
        // aka by defualt function
        println!("greet from anime community ");
    }
}
struct Cartoom {}

struct OnePiece {}
impl Anime for Cartoom {}
impl Anime for OnePiece {
    fn greet(&self) {
        // we are overwriting the given function
        println!("greet from one piece community .....");
    }
}

fn main() {
    let a = Cartoom {};
    let b = OnePiece {};
    a.greet();
    b.greet();
}
