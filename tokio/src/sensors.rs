use tokio::time::{Duration, sleep};

pub async fn get_temperature() -> f64 {
    println!("Reading temperature...");
    sleep(Duration::from_secs(1)).await;
    println!("Temperature received");
    23.5
}

pub async fn get_humidity() -> f64 {
    println!("Reading humidity...");
    sleep(Duration::from_secs(2)).await;
    println!("Humidity received");
    45.0
}

pub async fn get_co2() -> u32 {
    println!("Reading CO2...");
    sleep(Duration::from_secs(3)).await;
    println!("CO2 received");
    650
}
