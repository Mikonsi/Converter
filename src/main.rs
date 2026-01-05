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

    // println!("Tests Args: \nAmount: {} \nUnit: {} \nTarget: {} ", amount, unit, target);

    // Validation:
    const TEMP_UNITS: [&str; 3] = ["C", "F", "K"];
    const WEIGHT_UNITS: [&str; 12] = ["KG", "G", "MG", "T", "TON", "TONS", "OZ", "OUNCES", "LBS", "POUNDS", "STONE", "S"];
    const DISTANCE_UNITS: [&str; 7] = ["KM", "M", "CM", "MM", "FT", "IN", "MI"];
        const TIME_UNITS: [&str; 17] = ["SECONDS", "SECOND", "SEC", "S", "MINUTE", "MINUTES", "MIN", "M", "HOURS", "HOUR", "H", "DAY", "DAYS", "D", "YEAR", "YEARS", "Y"];
    
// Validation and Instantiating Enums:
    let conversion_target = if TEMP_UNITS.contains(&unit.as_str()) && TEMP_UNITS.contains(&target.as_str()) {
        // Temps:
        match unit.as_str() {
            "C" => Measurments::Temp(Temps::C(amount)),
            "F" => Measurments::Temp(Temps::F(amount)),
            "K" => Measurments::Temp(Temps::K(amount)),
            _ => unreachable!(),
        }
    } else if WEIGHT_UNITS.contains(&unit.as_str()) && WEIGHT_UNITS.contains(&target.as_str()) {
        // Weights:
        match unit.as_str() {
            "KG" => Measurments::Weight(Weights::KG(amount)),
            "G" => Measurments::Weight(Weights::G(amount)),
            "MG" => Measurments::Weight(Weights::MG(amount)),
            "T" | "TON" | "TONS" => Measurments::Weight(Weights::T(amount)),
            "OZ" => Measurments::Weight(Weights::OZ(amount)),
            "LBS" | "POUNDS" => Measurments::Weight(Weights::LBS(amount)),
            "S" | "STONE" => Measurments::Weight(Weights::S(amount)),
            _ => unreachable!(),
        }
    } else if DISTANCE_UNITS.contains(&unit.as_str()) && DISTANCE_UNITS.contains(&target.as_str()) {
        // Distances:
        match unit.as_str() {
            "KM" => Measurments::Distance(Distances::KM(amount)),
            "M" => Measurments::Distance(Distances::M(amount)),
            "CM" => Measurments::Distance(Distances::CM(amount)),
            "MM" => Measurments::Distance(Distances::MM(amount)),
            "FT" => Measurments::Distance(Distances::FT(amount)),
            "IN" => Measurments::Distance(Distances::IN(amount)),
            "MI" => Measurments::Distance(Distances::MI(amount)),
            _ => unreachable!(),
        }
    } else if TIME_UNITS.contains(&unit.as_str()) && TIME_UNITS.contains(&target.as_str()) {
        // Time Units:
        match unit.as_str() {
            "SECONDS" | "SECOND" | "SEC" | "S" => Measurments::Time(Times::SECONDS(amount)),
            "MINUTES" | "MINUTE" | "MIN" | "M" => Measurments::Time(Times::MINUTES(amount)),
            "HOURS" | "HOUR" | "H" => Measurments::Time(Times::HOURS(amount)),
            "DAY" | "DAYS" | "D" => Measurments::Time(Times::DAYS(amount)),
            "YEAR" | "YEARS" | "Y" => Measurments::Time(Times::YEARS(amount)),
            _ => unreachable!(),
        }
    } else {
        panic!("Invalid type or type combination");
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
        match self {
            //Temps:
            Measurments::Temp(t) => {
                let as_base = match t {
                    Temps::C(val) => *val,
                    Temps::F(val) => (val - 32.0) * 5.0/9.0,
                    Temps::K(val) => val - 273.15,
                };
                match target {
                    "C" => as_base,
                    "F" => as_base * (9.0/5.0) + 32.0,
                    "K" => as_base +  273.15,
                    _ => panic!("Incorrect target type for temperature conversion"),
                }
            },

            // Weights:
            Measurments::Weight(w) => {
                let as_base = match w {
                    Weights::T(val) => val * 1000.0,
                    Weights::KG(val) => *val,
                    Weights::G(val) => val * 0.001,
                    Weights::MG(val) => val * 0.000001,
                    Weights::OZ(val) => val * 0.02835,
                    Weights::LBS(val) => val * 0.4536,
                    Weights::S(val) => val * 6.35,
                };
                match target {
                    "T" | "TONS" | "TON" => as_base / 1000.0,
                    "KG" => as_base,
                    "G" => as_base * 1000.0,
                    "MG" => as_base * 1000000.0,
                    "OZ" | "OUNCES" => as_base * 35.274,
                    "LBS" | "POUNDS" => as_base * 2.2046,
                    "S"| "STONE" => as_base * (1.0/6.35),
                    _ => panic!("Incorrect target type for weight conversion"),
                }
            },

            // Distances:
            Measurments::Distance(d) => {
                let as_base = match d {
                    Distances::KM(val) => *val,
                    Distances::M(val) => val/1000.0,
                    Distances::MM(val) => val / 1000000.0,
                    Distances::CM(val) => val / 100000.0,
                    Distances::FT(val) => val / 3280.84,
                    Distances::IN(val) => val / 39370.1,
                    Distances::MI(val) => val * 1.60934,
                };
                match target {
                    "KM" => as_base,
                    "M"  => as_base * 1000.0,
                    "CM" => as_base * 100000.0,
                    "MM" => as_base * 1000000.0,
                    "FT" => as_base * 3280.84,
                    "IN" => as_base * 39370.1,
                    "MI" => as_base / 1.60934,
                    _ => panic!("Incorrect target type for distance conversion"),
                }
            },

            //Times
            Measurments::Time(time) => {
                let as_base = match time {
                    Times::DAYS(val) => *val,
                    Times::SECONDS(val) => val / 86400.0,
                    Times::MINUTES(val) => val / 1440.0,
                    Times::HOURS(val) => val / 24.0,
                    Times::YEARS(val) => val * 365.0,
                };
                match target {
                    "SECONDS" | "SECOND" | "SEC" | "S" => as_base * 86400.0,
                    "MINUTES" | "MINUTE" | "MIN" | "M" => as_base * 1440.0,
                    "HOURS" | "HOUR" | "H" => as_base * 24.0, 
                    "DAYS" | "DAY" | "D" => as_base,
                    "YEARS" | "YEAR" | "Y" => as_base / 365.0,
                    _ => panic!("Incorrect target type for time conversion"),
                }
            }
        }
    }
}

