use tokio;

pub async fn run() {
    let room_name = String::from("Room A101");
    let room_for_task = String::clone(&room_name);
    println!("Pointer Addr of room_name: {:p}", room_name.as_ptr());

    let handle = tokio::spawn(async move {
        println!("Monitoring room {room_name}");
        println!("Pointer Addr of room_name in the async function: {:p}", room_name.as_ptr());
    });

    println!("Pointer Addr of room_for_task: {:p}", room_for_task.as_ptr());

    handle.await.unwrap();
}