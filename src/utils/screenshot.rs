use std::fs;
use xcap::image::RgbaImage;
use xcap::Monitor;
use std::process::Command;
use regex::Regex;

use crate::utils::server_tools::ServerApi;

const INVALID: [&str; 6] = 
    ["chatgpt",
        "deepseek",
        "copilot",
        "claude",
        "gemini",
        "grok"
    ];


pub fn check_if_tesseract_exists() -> Result<(), String>{
    let _ = Command::new("tesseract")
        .output()
        .map_err(|_| "Tesseract not found".to_owned())?;
    Ok(())
}

fn take_screenshots() -> Vec<RgbaImage> {
    let mut images = Vec::new();
    for monitor in Monitor::all().unwrap() {
        images.push(monitor.capture_image().unwrap());
    }
    images
}

fn check_if_invalid(path: &str) -> Option<&'static str> {
    let screen_input = use_tesseract_to_get_content(path);
    for word in INVALID {
        let pattern = format!(r"(?i)\b{}\b", regex::escape(word));
        let re = Regex::new(&pattern).unwrap();
        if re.is_match(&screen_input) {
            return Some(word);
        }
    }
    None
}


fn use_tesseract_to_get_content(path: &str) -> String {
    let output = Command::new("tesseract")
        .arg(path)
        .arg("stdout")
        .output()
        .expect("Failed to execute tesseract");

    if output.status.success() {
        String::from_utf8_lossy(&output.stdout).to_string()
    } else {
        "".to_string()
    }
}



fn generate_new_name(spotted: String, email: String) -> String{
    let name = email.split_once('@').unwrap().0.replace('.', "-");
    format!("./workspace/{}-{}.png", name, spotted )
}


pub async fn running_screenshot_function(server: &ServerApi) {
    let images = take_screenshots();
    for (index, image) in images.into_iter().enumerate() {
        let path = format!("./workspace/monitor-{}.png", index);
        image.save(&path).unwrap();
        if let Some(forbidden) = check_if_invalid(&path) {
            //println!("Found something, sending it now");
            let new_path = generate_new_name(forbidden.to_owned(), server.get_name());
            fs::rename(path, &new_path).unwrap();
            server.send_to_server(&new_path).await.unwrap();
        }
    }
}