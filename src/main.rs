use clap::Parser;

#[derive(Parser)]
#[command(author, version, about, long_about= None)]
struct Args {
    amount : f64,
    unit : String,
    target : String,
}

// Enums defined at bottom
fn main() {

    let args = Args::parse();
    let amount = args.amount;
    let unit = args.unit.to_string().to_uppercase();
    let target = args.target.to_uppercase();

    println!("Tests Args: \nAmount: {} \nUnit: {} \nTarget: {} ", amount, unit, target);

    // Validation:
    const TEMP_UNITS: [&str; 3] = ["C", "T", "K"];
    const WEIGHT_UNITS: [&str; 7] = ["KG", "G", "MG", "T", "OZ", "LBS", "S"];

    if TEMP_UNITS.contains(&unit.as_str()) && ! TEMP_UNITS.contains(&target.as_str()) {
        panic!("Incompatible Types");
    };
    if WEIGHT_UNITS.contains(&unit.as_str()) && ! WEIGHT_UNITS.contains(&target.as_str()) {
        panic!("Incompatible Type");
    };
    

    // Determining Type
    let conversion_target = match unit.as_str() {

        // Temps:
        "C" => Measurments::Temp(Temps::C(amount)),
        "F" => Measurments::Temp(Temps::F(amount)),
        "K" => Measurments::Temp(Temps::K(amount)),

        // Weights:
        "KG" => Measurments::Weight(Weights::KG(amount)),
        "G" => Measurments::Weight(Weights::G(amount)),
        "MG" => Measurments::Weight(Weights::MG(amount)),
        "T" => Measurments::Weight(Weights::T(amount)),
        "OZ" => Measurments::Weight(Weights::OZ(amount)),
        "LBS" =>Measurments::Weight( Weights::LBS(amount)),
        "S" => Measurments::Weight(Weights::S(amount)),

        //Panic
        _ => panic!("Invalid type: {}", unit), 
        };
    
    
    let result = conversion_target.convert_to(&target);

    println!("\n\t\t\t{} {} Converts to:\n\t\t\t{:.3} {}\n\n", amount, unit, result, target);
}

// Enums:

enum Measurments {
    Temp(Temps),
    Weight(Weights),
}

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
impl Measurments { 
    fn convert_to(&self, target: &str) -> f64 {
        // Converts to base unit:
        let as_base = match self {

            //Temps:
            Measurments::Temp(t) => match t {
                Temps::C(val) => *val,
                Temps::F(val) => (val - 32.0) * 5.0/9.0,
                Temps::K(val) => val - 273.15,
            },

            // Weights:
            Measurments::Weight(w) => match w {
                Weights::KG(val) => *val,
                Weights::G(val) => val * 0.001,
                Weights::MG(val) => val * 0.000001,
                Weights::T(val) => val * 1000.0,
                Weights::OZ(val) => val * (28.35),
                Weights::LBS(val) => val * 0.4536,
                Weights::S(val) => val * 6.35,
                },

            // Panic
            // &_ => panic!("Incorrect unit type"),
        };

        // Converts to target unit
        let converted_val = match target {

            // Temps:
            "C" => as_base,
            "F" => as_base * (9.0/5.0) + 32.0,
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
} 


