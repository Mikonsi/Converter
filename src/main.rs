use clap::Parser;

#[derive(Parser)]
#[command(author, version, about, long_about= None)]
struct Args {
    amount : i32,
    unit : String
}

// Enums defined at page bottom
fn main() {
    println!("Hello, world!");
}

enum Temps {
    C(f64), 
    F(f64),
    K(f64),
}
    
impl Temps { 
    fn to_cel(&self) -> f64 {
        match self {
            Temps::C(val) => *val,
            Temps::F(val) => (val - 32.0) * 5.0/9.0,
            Temps::K(val) => val - 273.15,
        }
    }
    fn to_target()
}


