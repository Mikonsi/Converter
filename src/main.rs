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
    
    

    let first_result = target_temp.to_cel();
    // let final_result = first_result.to_target(first_result, &target);
    println!("Result: {}", first_result);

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
}
    
    // Create a function that takes amount (as returned from to_cel) and
    // matches on target unit for conversion from cel to whatever target is

    
    
    // fn to_target(starting : &f64, &target: String) -> f64 {

    //     final_target = find_unit(&target, starting);
        
    //     match final_target {
    //         C => *starting,
    //         F => (9.0/5.0) * starting + 32.0,
    //         K => starting + 273.15,
    //         _ => panic!("Cannot convert to target from Celcius"),
    //     }
    // }

// fn find_unit(&unit: String, &amount: f64) -> Enum {
//     let target_temp = match unit.as_str() {
//         "C" => Temps::C(amount),
//         "F" => Temps::F(amount),
//         "K" => Temps::K(amount),
//         _ => panic!("Invalid type: {}", unit), 
//         };
//     return target_temp
// }
