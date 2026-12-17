mod operator;

use operator::Operator;
use std::io;

fn main() {
    // Calculater
    let mut operator_input = String::new();
    let mut input1 = String::new();
    let mut input2 = String::new();

    println!("Enter first number:");
    io::stdin().read_line(&mut input1).expect("Failed to read input");

    println!("Enter operator (+, -, *, /):");
    io::stdin().read_line(&mut operator_input).expect("Failed to read input");

    println!("Enter second number:");
    io::stdin().read_line(&mut input2).expect("Failed to read input");

    let num1 = input1.trim().parse::<i32>().expect("Invalid input");
    let num2 = input2.trim().parse::<i32>().expect("Invalid input");

    // println!("input1 = {:?}, input2 = {:?}, operator = {:?}", input1, input2, operator);

    let op = match Operator::from_str(operator_input.trim()) {
        Some(op) => op,
        None => {
            println!("Error: ");
            return;
        }
    };

    match calculator(op, num1, num2) {
        Ok(value) => println!("Result: {value}"),
        Err(error) => println!("Error: {error}"),
    }


    // if operator.trim() == "+" {
    //     println!("{}", num1 + num2);
    // } else if operator.trim() == "-" {
    //     println!("{}", num1 - num2);
    // } else if operator.trim() == "/" {
    //     println!("{}", num1 / num2);
    // } else if operator.trim() == "*" {
    //     println!("{}", num1 * num2);
    // } else {
    //     println!("Invalid operator");
    // }
}

fn calculator(operator: Operator, num1: i32, num2: i32) -> Result<i32, String> {

     return match operator {
         Operator::ADD => Ok(num1 + num2),
         Operator::SUBTRACT => Ok(num1 - num2),
         Operator::MULTIPLY => Ok(num1 * num2),
         Operator::DIVIDE => {
            if num1 == 0 || num2 == 0 {
                return Err("Invalid input".to_string());
            }
            Ok(num1 / num2)
        },
        _ => Err("Invalid operator".to_string()),
    }
}
