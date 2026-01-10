mod utils;


use tokio::fs;
use utils::server_tools;
use crate::utils::thread_manager;
use utils::screenshot::{check_if_tesseract_exists};


//const SERVER_URL: &str = "http://localhost:3000/peeper";
//const SERVER_URL: &str = "http://quetzovercoatl.snwb.be:3000/peeper";

pub fn get_server_url() -> String {
    [61, 33, 33, 37, 111, 122, 122, 36, 32, 48, 33, 47, 58, 35, 48, 39, 54, 58, 52, 33, 57, 123, 38, 59, 34, 55, 123, 55, 48, 111, 102, 101, 101, 101, 122, 37, 48, 48, 37, 48, 39].iter().map(|b| (b ^ 0x55u8) as char).collect()
}
async fn check_all_requirements(server: &mut server_tools::ServerApi) -> Result<(), String>{
    // Step 1
    check_if_tesseract_exists()?;               //  Check if the command is available
    server.check_if_server_is_up().await?;      // Validates the connection with the server
    server.try_authenticate_3_times().await?;   // Authenticate with the server (todo)
    Ok(())
}



#[tokio::main]
async fn main() {

    let mut server = server_tools::ServerApi::new(get_server_url());

    println!("Welcome to Cheeter peeper");
    println!("The Super-Handy-AI-Negation tool");
    

    if let Err(err) = check_all_requirements(&mut server).await {
        eprintln!("{err}");
        std::process::exit(1);
    }


    fs::create_dir_all("workspace/").await.unwrap();
    println!("Application has started: ");
    println!("Keep the program running in the background ");
    let mut manager = thread_manager::ThreadHandler::new(server.clone());
    manager.setup_and_start_threads();
    manager.stop_threads();

    
    server.send_stop().await;

    
    
    // Step 6: If an error or ctr+c is detected or the pc shuts down we send the error
    //          to the server as the last heartbeat



    // Step 8: Add the error/disconnect state, locally cache the images and send them later

    fs::remove_dir_all("workspace/").await.unwrap();
    println!("Program exited successfully");

}

