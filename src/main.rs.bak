use core::error;
use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::io::{BufRead, BufReader, Read};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::sync::{mpsc, Arc};
use std::thread;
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

fn get_startup_window_class() -> Result<Option<String>, Box<dyn Error>> {
    let output = Command::new("hyprctl")
        .args(["-j", "activewindow"])
        .output()?;

    if !output.status.success() {
        return Err("hyprctl aktif pencere bilgisini okuyamadı." .into());
    }

    let window : serde_json::Value = serde_json::from_slice(&output.stdout)?;

    Ok(
        window.get("class")
            .and_then(serde_json::Value::as_str)
            .filter(|class| !class.is_empty())
            .map(str::to_owned)
    )
}

fn main() -> Result<(), Box<dyn Error>> {
    let runtime   = env::var("XDG_RUNTIME_DIR")?;
    let instance  = env::var("HYPRLAND_INSTANCE_SIGNATURE")?;

    let socket = PathBuf::from(runtime)
        .join("hypr")
        .join(instance)
        .join(".socket2.sock");
    
    let mut class_act = get_startup_window_class()?;
    let mut since_act = class_act.as_ref().map(|_| Instant::now());

    if let Some(class) = &class_act {
        println!("Başlangıçta odakta : {class}");
    } else {
        println!("Başlangıçta odaklı pencere bulunamadı");
    }

    let mut totals : HashMap<String, Duration> = HashMap::new();

    let stream = UnixStream::connect(&socket)?;

    let (sender, receiver) = mpsc::channel::<String>();
    
    thread::spawn(move || {
        let mut reader = BufReader::new(stream);

        loop {
            let mut line = String::new();

            match reader.read_line(&mut line) {
                Ok(0) => break,
                Ok(_) => {
                    if sender.send(line).is_err() {
                        break;
                    }
                }
                
                Err(error) => {
                    eprintln!("Hyprland olay soketi okunamadı : {error}");
                    break;
                }
            }
        }
    });

    let running = Arc::new(AtomicBool::new(true));
    let running_for_handler = Arc::clone(&running);
    
    ctrlc::set_handler(move || { running_for_handler.store(false, Ordering::SeqCst); })?;

    println!("Süre ölçümü başladı. Durdurmak için CTRL + C");

    while running.load(Ordering::SeqCst) {
        match receiver.recv_timeout(Duration::from_millis(200)) {
            Ok(line) => {
                let event = line.trim_end();

                if let Some(data) = event.strip_prefix("activewindow>>") {
                    if let Some(class) = parse_window_class(data) {
                        if class_act.as_deref() != Some(class) {
                            finish_active(&mut class_act, &mut since_act, &mut totals);
                        
                            class_act = Some(class.to_owned());
                            since_act = Some(Instant::now());

                            println!("Şİmdi odakta : {class}");
                        }

                        else if class_act.is_some() {
                            finish_active(&mut class_act, &mut since_act, &mut totals);
                                
                            println!("Odaklı uygulama yok");
                        }
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                println!("Hyprland olay akışı kapandı.");
                break;
            }
        }
    }
    
    println!("Program kapatılıyor; Son oturumun tamamlanması bekleniyor");
    finish_active(&mut class_act, &mut since_act, &mut totals);

    Ok(())
}