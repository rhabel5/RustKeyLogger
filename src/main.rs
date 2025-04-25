use rdev::{listen, Event};

fn callback(event: Event) {
    if let Some(key) = event.name {
        println!("Key pressed: {}", key);
    }
}

fn main() {
    println!("Listening to key events...");

    if let Err(error) = listen(callback) {
        eprintln!("Error: {:?}", error);
    }
}