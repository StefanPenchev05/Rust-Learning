use std::time::Instant;

use crate::sensors::{get_co2, get_humidity, get_temperature};

pub async fn run() {
    println!("\n--- Sequential awaits ---");
    let start = Instant::now();

    let temperature = get_temperature().await;
    let humidity = get_humidity().await;
    let co2 = get_co2().await;

    println!("Results: {temperature}, {humidity}, {co2}");
    println!("Elapsed: {:?}", start.elapsed());
}
