use std::error::Error;
use std::process::Command;

fn main() -> Result<(), Box<dyn Error>> {
    let output = Command::new("hyprctl").args(["-j", "activewindow"]).output()?;

    if !output.status.success() {
        let error_message = String::from_utf8_lossy(&output.stderr);
        eprintln!("hyprctl hata verdi: {error_message}");
        return Ok(());
    }

    let window: serde_json::Value = serde_json::from_slice(&output.stdout)?;

    let Some(class) = window.get("class").and_then(serde_json::Value::as_str) else {
        println!("Hyprland şu anda aktif pencere bilgisi vermedi.");
        return Ok(())
    };

    let title = window.get("title").and_then(serde_json::Value::as_str).unwrap_or("(Başlık yok)");
    let pid = window.get("pid").and_then(serde_json::Value::as_i64).unwrap_or(0);

    println!("Uygulama sınıfı : {class}");
    println!("Pencere başlığı : {title}");
    println!("Süreç kimliği   : {pid}"  );

    Ok(())
}