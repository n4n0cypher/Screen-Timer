use std::env;
use std::error::Error;
use std::io::{BufRead, BufReader};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

use serde_json::StreamDeserializer;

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
            println!("Odak değişti; Hyprland verisi {data}");
        }
    }

    Ok(())
}