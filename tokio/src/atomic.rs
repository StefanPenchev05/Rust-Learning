use std::{ sync::{ Arc, atomic::{ AtomicU32, Ordering } }, thread::{ self, JoinHandle } };

pub fn run() {
    let counter = Arc::new(AtomicU32::new(0u32));
    let mut handles: Vec<JoinHandle<()>> = Vec::new();

    for _ in 0..4 {
        let counter_x = Arc::clone(&counter);
        handles.push(
            thread::spawn(move || {
                for _ in 0..1000 {
                    counter_x.fetch_add(1, Ordering::Relaxed);
                }
            })
        );
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Total counter: {}", counter.load(Ordering::Relaxed));
}
