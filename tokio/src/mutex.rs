use std::{ sync::{ Arc, Mutex as StdMutex }, thread::{ self, JoinHandle as StdJoinHandle } };
use tokio::sync::Mutex as AsyncMutex;
use tokio::task::JoinHandle as AsyncJoinHandle;

pub async fn run() {
    // experiment_f();
    experiment_g().await;
    //experiment_h().await;
}

fn experiment_f() {
    let mut handles: Vec<StdJoinHandle<()>> = Vec::new();
    let counter = Arc::new(StdMutex::new(0u32));

    for i in 0..3 {
        let counter_x = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            {
                let mut guard = counter_x.lock().unwrap();
                *guard += 1000;
            }

            println!("Thread {} finished", i);
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Final counter: {}", *counter.lock().unwrap());
}

async fn experiment_g() {
    let counter = Arc::new(StdMutex::new(0u32));

    let counter_a = Arc::clone(&counter);
    let counter_b = Arc::clone(&counter);
    let counter_c = Arc::clone(&counter);

    let handle_a = tokio::spawn(async move {
        for _ in 0..1000 {
            {
                let mut guard = counter_a.lock().unwrap();
                *guard += 1;
            }

            tokio::task::yield_now().await;
        }
    });

    let handle_b = tokio::spawn(async move {
        for _ in 0..1000 {
            {
                let mut guard = counter_b.lock().unwrap();
                *guard += 1;
            }

            tokio::task::yield_now().await;
        }
    });

    let handle_c = tokio::spawn(async move {
        for _ in 0..1000 {
            {
                let mut guard = counter_c.lock().unwrap();
                *guard += 1;
            }

            tokio::task::yield_now().await;
        }
    });

    handle_a.await.unwrap();
    handle_b.await.unwrap();
    handle_c.await.unwrap();

    println!("Final counter: {}", *counter.lock().unwrap());
}

async fn experiment_h() {
    let counter = Arc::new(AsyncMutex::new(0u32));
    let mut handles: Vec<AsyncJoinHandle<()>> = Vec::new();

    for _ in 0..3 {
        let counter_x = Arc::clone(&counter);
        let handle = tokio::spawn(async move {
            for _ in 0..1000 {
                {
                    let mut guard = counter_x.lock().await;
                    *guard += 1;
                }

                tokio::task::yield_now().await;
            }
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.await.unwrap();
    }

    println!("Final counter: {}", *counter.lock().await);
}
