use std::{ sync::{ Arc, Mutex }, thread::{ self, sleep }, time::Duration };

pub async fn run() {
    let resource_a = Arc::new(Mutex::new(0u32));
    let resource_b = Arc::new(Mutex::new(0u32));

    let resourse_a_handle_a = Arc::clone(&resource_a);
    let resourse_b_handle_a = Arc::clone(&resource_b);
    let handle_a = thread::spawn(move || {
        let _a = resourse_a_handle_a.lock().unwrap();
        println!("Handle A grabed resource_a");

        sleep(Duration::from_secs(2));

        println!("Handle A is waiting for resourse_b");
        let _b = resourse_b_handle_a.lock().unwrap();
    });

    let resourse_a_handle_b = Arc::clone(&resource_a);
    let resourse_b_handle_b = Arc::clone(&resource_b);
    let handle_b = thread::spawn(move || {
        let _a = resourse_a_handle_b.lock().unwrap();
        println!("Handle B grabed resource_b");

        sleep(Duration::from_secs(2));

        println!("Handle B is waiting for resourse_a");
        let _b = resourse_b_handle_b.lock().unwrap();
    });

    handle_a.join().unwrap();
    handle_b.join().unwrap();
    println!("All done!"); // This line will NEVER print!
}
