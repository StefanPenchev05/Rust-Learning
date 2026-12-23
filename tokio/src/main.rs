mod join_demo;
mod sensors;
mod sequential_demo;
mod spawn_demo;
mod async_lifetime;
mod arc;
mod mutex;
mod deadlock;
mod atomic;

use std::time::Instant;

#[tokio::main]
async fn main() {
    println!("Application started");
    let total_start = Instant::now();

    // sequential_demo::run().await;
    // join_demo::run().await;
    // spawn_demo::run().await;
    // async_lifetime::run().await;
    // arc::run().await;
    // mutex::run().await;
    // deadlock::run().await;

    atomic::run();

    println!("Total time: {:?}", total_start.elapsed());
}
