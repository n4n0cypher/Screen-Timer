use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::io::{BufRead, BufReader, };
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn parse_window_class(data : &str) -> Option<&str> {
    let (class, _title) = data.split_once(',')?;

    if class.is_empty() { None }
    else { Some(class) }
}

fn format_duration(duration : Duration) -> String {
    let total_seconds = duration.as_secs();
    let hours = total_seconds / 3600;
    let minutes = (total_seconds % 3600) / 60;
    let seconds = total_seconds % 60;

    format!("{hours:02}:{minutes:02}:{seconds:02}")
}

fn finish_active(
    active_class : &mut Option<String>, 
    active_since : &mut Option<Instant>, 
    totals       : &mut HashMap<String, Duration>
) {
    if let(Some(class), Some(started_at)) = (active_class.take(), active_since.take()) {
        let elapsed = started_at.elapsed();
        let total = totals.entry(class.clone()).or_insert(Duration::ZERO);
    
        *total += elapsed;

        println!(
            "{class} oturumu : {} | Bellekteki toplam : {}", 
            format_duration(elapsed),
            format_duration(*total)
        );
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

    let mut active_class : Option<String> = None;
    let mut active_since : Option<Instant> = None;

    let mut totals : HashMap<String, Duration> = HashMap::new();

    println!("Süre ölçümü başladı, durdurmak için Ctrl + C");

    loop {
        line.clear();

        let bytes = reader.read_line(&mut line)?;
        
        if bytes == 0 {
            println!("Olay akışı kapandı");
            break;
        }

        let event = line.trim_end();

        if let Some(data) = event.strip_prefix("activewindow>>") {
            if let Some(class) = parse_window_class(data) {
                if active_class.as_deref() != Some(class) {
                    finish_active(&mut active_class, &mut active_since, &mut totals);
                
                    active_class = Some(class.to_owned());
                    active_since = Some(Instant::now());

                    println!("Şimdi odakta : {class}")
                }
            } else if active_class.is_some() {
                finish_active(&mut active_class, &mut active_since, &mut totals);
            
                println!("Odaklı uygulama yok");
            }
        }
    }

    Ok(())
}