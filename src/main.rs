use clap::Parser;

#[derive(Parser)]
#[command(author, version, about, long_about= None)]
struct Args {
    amount : f64,
    unit : String,
    target : String,
}

// Enums defined at page bottom
fn main() {

    let args = Args::parse();
    let amount = args.amount;
    let unit = args.unit.to_string().to_uppercase();
    let target = args.target.to_uppercase();

    println!("Tests Args: \nAmount: {} \nUnit: {} \nTarget: {} ", amount, unit, target);
    
    let target_temp = match unit.as_str() {
        "C" => Temps::C(amount),
        "F" => Temps::F(amount),
        "K" => Temps::K(amount),
        _ => panic!("Invalid type: {}", unit), 
        };
    
        
    
    let result = target_temp.to_cel(&target);



    println!("Result: {}{}", result, target);
}

enum Temps {
    C(f64), 
    F(f64),
    K(f64),
}
    
impl Temps { 
    fn to_cel(&self, target: &str) -> f64 {
        let as_base = match self {
            Temps::C(val) => *val,
            Temps::F(val) => (val - 32.0) * 5.0/9.0,
            Temps::K(val) => val - 273.15,
        };
        let converted_val = match target {
            "C" => as_base,
            "F" => (9.0/5.0) * as_base + 32.0,
            "K" => as_base +  273.15,
            &_ => panic!("Incorrect target type"), 
        };
        converted_val
    }
}

enum Weights {
    T(f64),
    KG(f64),
    G(f64),
    MG(f64),
    OZ(f64),
    LBS(f64),
    S(f64)
}

impl Weights {
    fn to_kg(&self, target: &str) -> f64 {
        let as_kg = match self {
            Weights::KG(val) => *val,
            Weights::G(val) => val * 0.001,
            Weights::MG(val) => val * 0.000001,
            Weights::T(val) => val * 1000,
            Weights::OZ(val) => val * (28.35),
            Weights::LBS(val) => val * .4536,
            Weights::S(val) => val * 6.35,
        };
        let result = match target {
            "T" => as_kg / 1000,
            "KG" => as_kg,
            "G" => as_kg * 1000,
            "MG" => as_kg * 1000000,
            "OZ" => as_kg * 35.274,
            "LBS" => as_kg * 2.2046,
            "S" => as_kg* (1/6.35),
        };
        result
    }
    
}  
