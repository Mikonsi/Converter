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
    
    let conversion_target = match unit.as_str() {
        // Temps:
        "C" => Temps::C(amount),
        "F" => Temps::F(amount),
        "K" => Temps::K(amount),
        // Weights:
        "KG" => Weights::KG(amount),
        "G" => Weights::G(amount),
        "MG" => Weights::MG(amount),
        "T" => Weights::T(amount),
        "OZ" => Weights::OZ(amount),
        "LBS" => Weights::LBS(amount),
        "S" => Weights::S(amount),     
        //Panic
        _ => panic!("Invalid type: {}", unit), 
        };
    
        
    
    let result = conversion_target.convert_to(&target);



    println!("Result: {}{}", result, target);
}

// Enums:
enum Temps {
    C(f64), 
    F(f64),
    K(f64),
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


// Conversion Function:
// impl Temps { 
    fn convert_to(&self, target: &str) -> f64 {
        let as_base = match self {
            //Temps:
            Temps::C(val) => *val,
            Temps::F(val) => (val - 32.0) * 5.0/9.0,
            Temps::K(val) => val - 273.15,
            // Weights:
            Weights::KG(val) => *val,
            Weights::G(val) => val * 0.001,
            Weights::MG(val) => val * 0.000001,
            Weights::T(val) => val * 1000.0,
            Weights::OZ(val) => val * (28.35),
            Weights::LBS(val) => val * 0.4536,
            Weights::S(val) => val * 6.35,
            // Panic
            &_ => panic!("Incorrect unit type")
        };
        let converted_val = match target {
            // Temps:
            "C" => as_base,
            "F" => (9.0/5.0) * as_base + 32.0,
            "K" => as_base +  273.15,
            // Weights:
            "T" => as_base / 1000.0,
            "KG" => as_base,
            "G" => as_base * 1000.0,
            "MG" => as_base * 1000000.0,
            "OZ" => as_base * 35.274,
            "LBS" => as_base * 2.2046,
            "S" => as_base * (1.0/6.35),
            // Panic
            &_ => panic!("Incorrect target type"), 
        };
        converted_val
    }
// } This closes the commented out impl stmt

// enum Weights {
//     T(f64),
//     KG(f64),
//     G(f64),
//     MG(f64),
//     OZ(f64),
//     LBS(f64),
//     S(f64)
// }

// impl Weights {
//     fn to_kg(&self, target: &str) -> f64 {
//         let as_kg = match self {
//             Weights::KG(val) => *val,
//             Weights::G(val) => val * 0.001,
//             Weights::MG(val) => val * 0.000001,
//             Weights::T(val) => val * 1000,
//             Weights::OZ(val) => val * (28.35),
//             Weights::LBS(val) => val * .4536,
//             Weights::S(val) => val * 6.35,
//         };
//         let result = match target {
//             "T" => as_kg / 1000,
//             "KG" => as_kg,
//             "G" => as_kg * 1000,
//             "MG" => as_kg * 1000000,
//             "OZ" => as_kg * 35.274,
//             "LBS" => as_kg * 2.2046,
//             "S" => as_kg* (1/6.35),
//         };
//         result
//     }
    
// }  
