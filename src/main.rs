mod utils;

use tokio::fs;
use utils::server_tools;
use crate::utils::thread_manager;
use utils::screenshot::{check_if_tesseract_exists};


const SERVER_URL: &str = "http://localhost:3000/peeper";
//const SERVER_URL: &str = "http://quetzovercoatl.snwb.be:3000/peeper";

async fn check_all_requirements(server: &mut server_tools::ServerApi) -> Result<(), String>{
    // Step 1
    check_if_tesseract_exists()?;               //  Check if the command is available
    server.check_if_server_is_up().await?;      // Validates the connection with the server
    server.try_authenticate_3_times().await?;   // Authenticate with the server (todo)
    Ok(())
}

#[tokio::main]
async fn main() {
    let mut server = server_tools::ServerApi::new(SERVER_URL);

    println!("Welcome to Cheeter peeper");
    println!("The Super-Handy-AI-Negation tool");
    
    fs::create_dir_all("workspace/").await.unwrap();


    if let Err(err) = check_all_requirements(&mut server).await {
        eprintln!("{err}");
        std::process::exit(1);
    }
    


    println!("Application has started: ");
    println!("Keep the program running in the background ");
    let mut manager = thread_manager::ThreadHandler::new(server.clone());
    manager.setup_and_start_threads();
    manager.stop_threads();

    
    server.send_stop().await;

    
    
    // Step 6: If an error or ctr+c is detected or the pc shuts down we send the error
    //          to the server as the last heartbeat



    // Step 8: Add the error/disconnect state, locally cache the images and send them later

    println!("Program exited successfully");

   

}

