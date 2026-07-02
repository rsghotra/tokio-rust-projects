use std::io;
use serde::Deserialize;
use colored::*;

//https://www.youtube.com/watch?v=kV4a_fOGVQg
//Struct to deserialize json response from openWeatherMapApi: 24d45ba796aaf95ffd6e715f1a33bf7d
#[derive(Deserialize, Debug)]
struct WeatherResponse {
    weather: Vec<Weather>,
    main: Main,
    wind: Wind,
    name: String,
}

//struct to represent Weather description
#[derive(Deserialize, Debug)]
struct Weather {
    description: String,
}

//struct to represent main weather parameters
#[derive(Deserialize, Debug)]
struct Main {
    temp: f64,
    humidity: f64,
    pressure: f64,
}

//struct to represent Wind info
#[derive(Deserialize, Debug)]
struct Wind {
    speed: f64,
}

//Function to get the weather info from the OpenWeatherMapApi
fn get_weather_info(city: &str, country_code: &str, api_key: &str) -> Result<WeatherResponse, reqwest::Error> {
    let url = format!("http://api.openweathermap.org/data/2.5/weather?q={},{}&units=metric&appid={}", city, country_code, api_key);

    //blocking GET request
    let response = reqwest::blocking::get(&url)?;

    let response_json:WeatherResponse = response.json::<WeatherResponse>()?;

    Ok(response_json)
}

//Function to display the weather information
fn display_weather_info(response: &WeatherResponse) {
    //Extract the weather information from the response
    let description = &response.weather[0].description;
    let temperature = response.main.temp;
    let humidity =  response.main.humidity;
    let pressure = response.main.pressure;
    let wind_speed = response.wind.speed;

    //formatting weather information into a string
    let weather_text = format!(
        "Weather in {}: {} {}
        > Temperature: {:.1}C,
        > Humidity: {:.1}%,
        > Pressure: {:.1} hPa,
        > Wind Speed: {:.1} m/s",
        response.name,
        description,
        get_temp_emoji(temperature),
        temperature,
        humidity,
        pressure,
        wind_speed,
    );

    //coloring weather text based on weather conditions
    let weather_text_colored = match description.as_str() {
        "clear sky" => weather_text.bright_yellow(),
        "few clouds" | "scattered clouds" | "broken clouds" => weather_text.bright_blue(),
        _ => weather_text.normal(),
    };

    //print the colored weather info
    println!("{}", weather_text_colored);
}



fn get_temp_emoji(temperature: f64) -> &'static str {
    if temperature < 0.0 {
        "❄️"
    } else if temperature >= 0.0 && temperature < 10.0 {
        "☁️"
    } else if temperature >= 10.0 && temperature < 20.0 {
        "⛅"
    } else if temperature >= 20.0 && temperature < 30.0 {
        "⛅"
    } else {
        "🔥"
    }
}

fn main () {
    println!("{}", "Welcome to Weather station!".bright_yellow());

    loop {
        println!("{}", "Please enter the name of the city:".bright_green());
        let mut city = String::new();
        io::stdin().read_line(&mut city).expect("Failed to read input");
        let city = city.trim();


        println!("{}", "Please enter the country code (e.g., US for United States):".bright_green());
        let mut country_code = String::new();
        io::stdin().read_line(&mut country_code).expect("Failed to read input");
        let country_code = country_code.trim();

        let api_key = "24d45ba796aaf95ffd6e715f1a33bf7d";

        //calling the fundtion to fetch the weaither information
        match get_weather_info(&city, &country_code, api_key) {
            Ok(response) => {
                display_weather_info(&response);
            }
            Err(err) => {
                eprint!("Error: {}", err);
            }
        }

        println!("{}", "Do you wnat to search for weather in another city? (yes/no):".bright_green());

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read input");
        let input = input.trim().to_lowercase();

        if input != "yes" {
            println!("Thank you for using our software!");
            break;
        }

    }
}