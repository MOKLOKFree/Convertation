use std::io;
const C: f32 = 32.0;
fn c_to_f(celsius: f32) -> f32{
    (celsius * (9.0 / 5.0)) + C
}
fn f_to_c(farengeitum: f32) -> f32{
    (farengeitum - C) * (5.0 / 9.0)
}
fn main() {
    println!("temperature convertor\n 1) C to F\n 2) F to C");
    let mut user_choice = String::new();
    io::stdin().read_line(&mut user_choice).unwrap();
    let n_choice = user_choice
        .trim()
        .parse::<u8>()
        .expect("please write number");
    println!("print a temperature");
    let mut user_input = String::new();

    io::stdin().read_line(&mut user_input).unwrap();
    let temperature = user_input
        .trim()
        .parse::<f32>()
        .expect("please write number");
    if n_choice == 1{
        println!("Fahrenheit {:.2}", c_to_f(temperature));
    }
    else if n_choice == 2 {
        println!("Celsius {:.2}", f_to_c(temperature));
    }
    else {
        println!("undefined type of convertation")
    }
    println!("press Enter, to exit...");
    let mut exit = String::new();
    io::stdin().read_line(&mut exit).unwrap();
}
