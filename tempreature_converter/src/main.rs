use dialoguer::{Select, theme::ColorfulTheme};
use std::io;

#[derive(Debug, PartialEq)]
enum TemperatureUnit {
    Celsius,
    Fahrenheit,
    Kelvin,
    Exit,
}

fn choose_temperature_unit() -> TemperatureUnit {
    let options = vec!["Celsius", "Fahrenheit", "Kelvin", "Exit"];

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Choose temperature unit")
        .items(&options)
        .default(0)
        .interact()
        .unwrap();

    match selection {
        0 => TemperatureUnit::Celsius,
        1 => TemperatureUnit::Fahrenheit,
        2 => TemperatureUnit::Kelvin,
        3 => TemperatureUnit::Exit,
        _ => unreachable!(),
    }
}

fn choose_convert_tempreature() -> TemperatureUnit {
    let options = vec!["Celsius", "Fahrenheit", "Kelvin", "Exit"];

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select unit to change with")
        .items(&options)
        .default(0)
        .interact()
        .unwrap();

    match selection {
        0 => TemperatureUnit::Celsius,
        1 => TemperatureUnit::Fahrenheit,
        2 => TemperatureUnit::Kelvin,
        3 => TemperatureUnit::Exit,
        _ => unreachable!(),
    }
}

#[derive(Debug)]
struct Tempreature {
    value: f32,
    unit: TemperatureUnit,
}

impl Tempreature {
    fn convert_to_celsius(&self) -> f32 {
        match self.unit {
            TemperatureUnit::Celsius => self.value,
            TemperatureUnit::Fahrenheit => (self.value - 32.0) * 5.0 / 9.0,
            TemperatureUnit::Kelvin => self.value - 273.15,
            TemperatureUnit::Exit => unreachable!(),
        }
    }

    fn convert_to_fahrenheit(&self) -> f32 {
        match self.unit {
            TemperatureUnit::Celsius => (self.value * 9.0 / 5.0) + 32.0,
            TemperatureUnit::Fahrenheit => self.value,
            TemperatureUnit::Kelvin => (self.value - 273.15) * 9.0 / 5.0 + 32.0,
            TemperatureUnit::Exit => unreachable!(),
        }
    }

    fn convert_to_kelvin(&self) -> f32 {
        match self.unit {
            TemperatureUnit::Celsius => self.value + 273.15,
            TemperatureUnit::Fahrenheit => (self.value - 32.0) * 5.0 / 9.0 + 273.15,
            TemperatureUnit::Kelvin => self.value,
            TemperatureUnit::Exit => unreachable!(),
        }
    }
}

fn takes_input() -> f32 {
    let mut user_input: String = String::new();

    println!("Please enter you tempreature");

    io::stdin()
        .read_line(&mut user_input)
        .expect("Error in taking user's input");

    let user_input: f32 = user_input
        .trim()
        .parse()
        .expect("Error in parsing the string");

    user_input
}

fn main() {
    let user_temp_unit: TemperatureUnit = choose_temperature_unit();

    if user_temp_unit == TemperatureUnit::Exit {
        println!("Exiting Temperature Converter...");
        return;
    } 

    let user_input: f32 = takes_input();

    let mut tempreature: Tempreature = Tempreature {
        value: user_input,
        unit: user_temp_unit,
    };

    println!("{tempreature:?}");

    loop {
        let tempreature_change_unit: TemperatureUnit = choose_convert_tempreature();

        match tempreature_change_unit {
            TemperatureUnit::Celsius => {
                let converted_temp: f32 = tempreature.convert_to_celsius();
                println!("Current Tempreature is {}°{:?}", tempreature.value, tempreature.unit);
                tempreature.value = converted_temp;
                // tempreature.unit = TemperatureUnit::Celsius;

                println!("Converted Temperature is {}°C", tempreature.value);
            }
            TemperatureUnit::Fahrenheit => {
                let converted_temp: f32 = tempreature.convert_to_fahrenheit();
                println!("Current Tempreature is {}°{:?}", tempreature.value, tempreature.unit);
                tempreature.value = converted_temp;
                // tempreature.unit = TemperatureUnit::Fahrenheit;

                println!("Converted Temperature is {}°F", tempreature.value);
            }
            TemperatureUnit::Kelvin => {
                let converted_temp: f32 = tempreature.convert_to_kelvin();
                println!("Current Tempreature is {}°{:?}", tempreature.value, tempreature.unit);
                tempreature.value = converted_temp;
                // tempreature.unit = TemperatureUnit::Kelvin;

                println!("Converted Temperature is {}°K", tempreature.value);
            }
            TemperatureUnit::Exit => {
                println!("Exitting tempreature converter");
                break;
            }
        }
    }
}