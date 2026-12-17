use std::env;
use std::error::Error;
use std::io::{BufRead, BufReader};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

use serde_json::error::Category::Data;

fn parse_window_class(data: &str) -> Option<&str> {
    let (class, _title) = data.split_once(',')?;

    if class.is_empty() {
        None
    } else {
        Some(class)
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let runtime_dir = env::var("XDG_RUNTIME_DIR")?;
    let instance = env::var("HYPRLAND_INSTANCE_SIGNATURE")?;

    let socket = PathBuf::from(runtime_dir)
        .join("hypr")
        .join(instance)
        .join(".socket2.sock");


    println!("Hyprland olay soketine bağlanılıyor : {}", socket.display());

    let stream = UnixStream::connect(&socket)?;
    let mut reader = BufReader::new(stream);
    let mut line = String::new();

    let mut last_class : Option<String> = None;

    println!("Odak değişiklikleri dinleniyor, Durdumak için CTRL + C");

    loop {
        line.clear();
        let bytesr = reader.read_line(&mut line)?;

        if bytesr == 0 {
            println!("Olay akışı kapandı");
            break;
        }

        let event = line.trim_end();

        if let Some(data) = event.strip_prefix("activewindow>>") {
            if let Some(class) = parse_window_class(data) {
                if last_class.as_deref() != Some(class) {
                    println!("Odaktaki uygulama değişti : {class}");
                    last_class = Some(class.to_owned());
                }
            }
            else {
                if last_class.is_some() {
                    println!("Odaklı uygulama yok.");
                }

                last_class = None;
            }
        }
    }

    Ok(())
}