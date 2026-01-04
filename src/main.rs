use clap::Parser;

#[derive(Parser)]
#[command(author, version, about, long_about= None)]
struct Args {
    amount : f32,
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
    const TEMP_UNITS: [&str; 3] = ["C", "F", "K"];
    const WEIGHT_UNITS: [&str; 7] = ["KG", "G", "MG", "T", "OZ", "LBS", "S"];
    const DISTANCE_UNITS: [&str; 7] = ["KM", "M", "CM", "MM", "FT", "IN", "MI"];
    const TIME_UNITS: [&str; 5] = ["SECONDS", "MINUTES", "HOURS", "DAYS", "YEARS"];
    

    // Validating inputs
    if TEMP_UNITS.contains(&unit.as_str()) && ! TEMP_UNITS.contains(&target.as_str()) {
        panic!("Incompatible Types");
    };
    if WEIGHT_UNITS.contains(&unit.as_str()) && ! WEIGHT_UNITS.contains(&target.as_str()) {
        panic!("Incompatible Type");
    };
    if DISTANCE_UNITS.contains(&unit.as_str()) && ! DISTANCE_UNITS.contains(&target.as_str()) {
        panic!("Incompatiable Types");
    };

    if TIME_UNITS.contains(&unit.as_str()) && ! TIME_UNITS.contains(&target.as_str()) {
        panic!("Incompatiable Types");
    };

    // TODO:
    // Repeat validation logic except if both original and target are in the same list, then the match logic occcurs
    // This way, short forms can be re-used. Also add multple options:
    // ex: day and days should both do the same thing.
    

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

        // Distances:
        "KM" => Measurments::Distance(Distances::KM(amount)),
        "M" => Measurments::Distance(Distances::M(amount)),
        "CM" => Measurments::Distance(Distances::CM(amount)),
        "MM" => Measurments::Distance(Distances::MM(amount)),
        "FT" => Measurments::Distance(Distances::FT(amount)),
        "IN" => Measurments::Distance(Distances::IN(amount)),
        "MI" => Measurments::Distance(Distances::MI(amount)),

        // Time Units:
        "SECONDS" => Measurments::Time(Times::SECONDS(amount)),
        "MINUTES" => Measurments::Time(Times::MINUTES(amount)),
        "HOURS" => Measurments::Time(Times::HOURS(amount)),
        "DAYS" => Measurments::Time(Times::DAYS(amount)),
        "YEARS" => Measurments::Time(Times::YEARS(amount)),
    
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
    Distance(Distances),
    Time(Times)
}

enum Temps {
    C(f32), 
    F(f32),
    K(f32),
}

enum Weights {
    T(f32),
    KG(f32),
    G(f32),
    MG(f32),
    OZ(f32),
    LBS(f32),
    S(f32)
}

enum Distances {
    KM(f32),
    M(f32),
    CM(f32),
    MM(f32),
    FT(f32),
    IN(f32),
    MI(f32),
}

enum Times {
    SECONDS(f32),
    MINUTES(f32),
    HOURS(f32),
    DAYS(f32),
    YEARS(f32),
}


// Conversion Function:
impl Measurments { 
    fn convert_to(&self, target: &str) -> f32 {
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

            // Distances:
            Measurments::Distance(d) => match d {
                Distances::KM(val) => *val,
                Distances::M(val) => val/1000.0,
                Distances::MM(val) => val / 1000000.0,
                Distances::CM(val) => val / 100000.0,
                Distances::FT(val) => val / 3280.84,
                Distances::IN(val) => val / 39370.1,
                Distances::MI(val) => val * 1.60934,
            }

            //Times
            Measurments::Time(time) => match time {
                Times::DAYS(val) => *val,
                Times::SECONDS(val) => val / 86400.0,
                Times::MINUTES(val) => val / 1440.0,
                Times::HOURS(val) => val / 24.0,
                Times::YEARS(val) => val * 365.0
            }
         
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

            // Distances:
            "KM" => as_base,
            "M"  => as_base * 1000.0,
            "CM" => as_base * 1000000.0,
            "MM" => as_base * 100000.0,
            "FT" => as_base * 3280.84,
            "IN" => as_base * 39370.1,
            "MI" => as_base / 1.60934,

            // Times:
            "SECONDS" => as_base * 86400.0,
            "MINUTES" => as_base * 1440.0,
            "HOURS" => as_base * 24.0, 
            "DAYS" => as_base,
            "YEARS" => as_base / 365.0,

            // Panic
            &_ => panic!("Incorrect target type"), 
        };
        converted_val
    }
} 


