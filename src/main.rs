use std::sync::{Arc,Mutex};
use std::thread;

fn main(){
    
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10{
        let counter_clone = Arc::clone(&counter);
        let handle = thread::spawn(move||{
            for _ in 0..1000{
                *counter_clone.lock().unwrap() += 1;
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Final counter value {}",*counter.lock().unwrap());

}
