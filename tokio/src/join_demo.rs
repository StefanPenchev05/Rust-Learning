use std::time::Instant;

use crate::sensors::{get_co2, get_humidity, get_temperature};

pub async fn run() {
    println!("\n--- Concurrent with join! ---");
    let start = Instant::now();

    let (temperature, humidity, co2) = tokio::join!(get_temperature(), get_humidity(), get_co2());

    println!("Results: {temperature}, {humidity}, {co2}");
    println!("Elapsed: {:?}", start.elapsed());
}
