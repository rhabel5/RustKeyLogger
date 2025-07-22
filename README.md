# RustKeyLogger

This project is a minimal keylogger written in Rust for educational and ethical purposes only.  
It listens for keyboard events and logs the pressed keys in real-time.

## Author
- Rayane Habel
- Wakil Youssouf

## Disclaimer

This project is strictly for learning purposes.
Do not use this tool on any system without explicit permission.
Keylogging without consent is illegal and unethical.
The authors decline any responsibility for misuse of this tool.

## Build

Make sure Rust is installed on your system.
To compile the project:

```bash
cargo build --release
```

The binary will be located in `target/release/`.

## Run

To run the keylogger:

```bash
cargo run --release
```

You can redirect the output to a file if needed:

```bash
cargo run --release > log.txt
```

## Example Output

```
[2025-07-14 19:14:17] Key Pressed: C
[2025-07-14 19:14:18] Key Pressed: Enter
[2025-07-14 19:14:19] Key Pressed: M
```
