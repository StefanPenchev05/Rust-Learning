use std::time::Instant;

use crate::sensors::{get_co2, get_humidity, get_temperature};

pub async fn run() {
    println!("\n--- Concurrent with tokio::spawn ---");
    let start = Instant::now();

    let temperature_handle = tokio::spawn(get_temperature());
    let humidity_handle = tokio::spawn(get_humidity());
    let co2_handle = tokio::spawn(get_co2());

    let temperature = match temperature_handle.await {
        Ok(value) => value,
        Err(error) => {
            eprintln!("Temperature task failed: {error}");
            return;
        }
    };

    let humidity = match humidity_handle.await {
        Ok(value) => value,
        Err(error) => {
            eprintln!("Humidity task failed: {error}");
            return;
        }
    };

    let co2 = match co2_handle.await {
        Ok(value) => value,
        Err(error) => {
            eprintln!("CO2 task failed: {error}");
            return;
        }
    };

    println!("Results: {temperature}, {humidity}, {co2}");
    println!("Elapsed: {:?}", start.elapsed());
}
