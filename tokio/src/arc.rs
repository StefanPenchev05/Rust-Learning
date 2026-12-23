use std::sync::Arc;
use tokio::time::{ Duration, sleep };

pub async fn run() {
    tutorial();
    experiment_e().await;
}

async fn experiment_e() {
    let room = Arc::new(String::from("Room A101"));

    println!("Strong count: {}", Arc::strong_count(&room));

    let room_a = Arc::clone(&room);
    let room_b = Arc::clone(&room);

    println!("Strong count: {}", Arc::strong_count(&room));

    let handle_a = tokio::spawn(async move {
        print!("Task A: {room_a}\n");

        println!("Task A pointer: {:p}", Arc::as_ptr(&room_a));

        sleep(Duration::from_secs(1)).await;

        println!("Task A finished: {room_a}");
    });

    let handle_b = tokio::spawn(async move {
        println!("Task B: {room_b}");
        println!("Task B pointer: {:p}", Arc::as_ptr(&room_b));

        sleep(Duration::from_secs(2)).await;

        println!("Task B finished: {room_b}");
    });

    handle_a.await.unwrap();
    println!("Count after Task A: {}", Arc::strong_count(&room));

    handle_b.await.unwrap();
    println!("Count after Task B: {}", Arc::strong_count(&room));
}

fn tutorial() {
    let room = Arc::new(String::from("Room A101"));

    println!("Strong reference count before the cloned pointers: {:}", Arc::strong_count(&room));

    let room_a = Arc::clone(&room);
    let room_b = Arc::clone(&room);

    println!("Room Arc Addr: {:p}", &room);
    println!("Room UTF-8 underlying Addr: {:p}", Arc::as_ptr(&room));

    println!("Room A Arc Addr: {:p}", &room_a);
    println!("Room A UTF-8 underlying Addr: {:p}", Arc::as_ptr(&room_a));

    println!("Room B Arc Addr: {:p}", &room_b);
    println!("Room B UTF-8 underlying Addr: {:p}", Arc::as_ptr(&room_b));

    println!("Strong reference count after the cloned pointer: {:}", Arc::strong_count(&room));

    drop(room_a);

    println!(
        "Strong reference count after a deletion of one of the cloned ptr: {:}",
        Arc::strong_count(&room)
    );
}
