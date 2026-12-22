use std::{
    env,
    error::Error,
    fs,
    io::{BufRead, BufReader},
    os::unix::net::UnixStream,
    path::PathBuf,
    process::Command,
    sync::{
        Arc, mpsc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use rusqlite::{Connection, params};

fn parse_window_class(data: &str) -> Option<&str> {
    let (class, _title) = data.split_once(',')?;

    if class.is_empty() {
        None
    } else {
        Some(class)
    }
}

fn format_duration_ms(duration_ms: i64) -> String {
    let tt_seconds = (duration_ms.max(0) / 1000) as u64;

    let hour = tt_seconds / 3600;
    let mins = (tt_seconds % 3600) / 60;
    let secs = tt_seconds % 60;

    format!("{hour:02}:{mins:02}:{secs:02}")
}

fn get_database() -> Result<PathBuf, Box<dyn Error>> {
    let database = if let Some(path) = env::var_os("XDG_DATA_HOME") {
        PathBuf::from(path)
    } else {
        let home = env::var_os("HOME").ok_or("HOME ortam değişkeni bulunamadı.")?;
        PathBuf::from(home).join(".local/share")
    };

    Ok(database.join("hypr-window-probe").join("usage.sqlite3"))
}

fn unix_time_ms() -> Result<i64, Box<dyn Error>> {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_millis()
        .min(i64::MAX as u128) as i64;

    Ok(ms)
}

fn get_startup_window() -> Result<Option<String>, Box<dyn Error>> {
    let oput = Command::new("hyprctl")
        .args(["-j", "activewindow"])
        .output()?;

    if !oput.status.success() {
        return Err("Hyprctl aktif pencere bilgisini okuyamadı...".into());
    }

    let win: serde_json::Value = serde_json::from_slice(&oput.stdout)?;

    Ok(win
        .get("class")
        .and_then(serde_json::Value::as_str)
        .filter(|class| !class.is_empty())
        .map(str::to_owned))
}

fn print_saved(connection: &Connection) -> rusqlite::Result<()> {
    let mut statement = connection.prepare(
        "
        SELECT app_class, SUM(duration_ms)
        FROM focus_sessions
        GROUP BY app_class
        ORDER BY app_class
        ",
    )?;

    let rows = statement.query_map([], |row| {
        let class: String = row.get(0)?;
        let tms: i64 = row.get(1)?;
        Ok((class, tms))
    })?;

    println!("Kaydedilmiş veri tabanı kayıtları:");

    for row in rows {
        let (class, tms) = row?;
        println!("  {class}: {}", format_duration_ms(tms));
    }

    Ok(())
}

fn finish_active(
    class_act: &mut Option<String>,
    since_act: &mut Option<Instant>,
    start_mls: &mut Option<i64>,
    connection: &Connection,
) -> Result<(), Box<dyn Error>> {
    let (Some(class), Some(started), Some(started_mls)) =
        (class_act.as_deref(), since_act.as_ref(), *start_mls)
    else {
        return Ok(());
    };

    let durms = started.elapsed().as_millis().min(i64::MAX as u128) as i64;

    connection.execute(
        "
        INSERT INTO focus_sessions (app_class, started_at_unix_ms, duration_ms)
        VALUES (?1, ?2, ?3)
        ",
        params![class, started_mls, durms],
    )?;

    let totms: i64 = connection.query_row(
        "
        SELECT COALESCE(SUM(duration_ms), 0)
        FROM focus_sessions
        WHERE app_class = ?1
        ",
        params![class],
        |row| row.get(0),
    )?;

    println!(
        "{class} oturumu: {} | kaydedilen toplam: {}",
        format_duration_ms(durms),
        format_duration_ms(totms)
    );

    class_act.take();
    since_act.take();
    start_mls.take();

    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let database = get_database()?;

    if let Some(parent) = database.parent() {
        fs::create_dir_all(parent)?;
    }

    let connection = Connection::open(&database)?;

    connection.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS focus_sessions (
            id INTEGER PRIMARY KEY,
            app_class TEXT NOT NULL,
            started_at_unix_ms INTEGER NOT NULL,
            duration_ms INTEGER NOT NULL CHECK (duration_ms >= 0)
        );

        CREATE INDEX IF NOT EXISTS idx_focus_sessions_app_class
        ON focus_sessions (app_class);
        ",
    )?;

    println!("Yerel veri tabanı: {}", database.display());
    print_saved(&connection)?;

    let runtime = env::var("XDG_RUNTIME_DIR")?;
    let instance = env::var("HYPRLAND_INSTANCE_SIGNATURE")?;

    let socket = PathBuf::from(runtime)
        .join("hypr")
        .join(instance)
        .join(".socket2.sock");

    let mut class_act = get_startup_window()?;
    let mut since_act = class_act.as_ref().map(|_| Instant::now());
    let mut start_mls = if class_act.is_some() {
        Some(unix_time_ms()?)
    } else {
        None
    };

    if let Some(class) = &class_act {
        println!("Başlangıç odağı: {class}");
    } else {
        println!("Başlangıç odağı: NULL");
    }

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
                    eprintln!("Hyprland olay soketi okunamıyor: {error}");
                    break;
                }
            }
        }
    });

    let running = Arc::new(AtomicBool::new(true));
    let running_fh = Arc::clone(&running);

    ctrlc::set_handler(move || {
        running_fh.store(false, Ordering::SeqCst);
    })?;

    println!("Süre ölçümü başladı, durdurmak için Ctrl+C.");

    while running.load(Ordering::SeqCst) {
        match receiver.recv_timeout(Duration::from_millis(200)) {
            Ok(line) => {
                let event = line.trim_end();

                if let Some(data) = event.strip_prefix("activewindow>>") {
                    if let Some(class) = parse_window_class(data) {
                        if class_act.as_deref() != Some(class) {
                            finish_active(
                                &mut class_act,
                                &mut since_act,
                                &mut start_mls,
                                &connection,
                            )?;

                            class_act = Some(class.to_owned());
                            since_act = Some(Instant::now());
                            start_mls = Some(unix_time_ms()?);

                            println!("Şimdi odakta: {class}");
                            println!("-------------------------------")
                        }
                    } else if class_act.is_some() {
                        finish_active(
                            &mut class_act,
                            &mut since_act,
                            &mut start_mls,
                            &connection,
                        )?;

                        println!("Odaklı uygulama yok.");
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

    println!("Program kapatılıyor; son oturum kaydediliyor.");

    finish_active(
        &mut class_act,
        &mut since_act,
        &mut start_mls,
        &connection,
    )?;

    Ok(())
}