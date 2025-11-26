mod utils;

use tokio::fs;
use utils::server_tools;
use crate::utils::thread_manager;
use utils::screenshot::{check_if_tesseract_exists};


//const SERVER_URL: &str = "http://localhost:3000/peeper";
const SERVER_URL: &str = "http://quetzovercoatl.snwb.be:3000/peeper";


#[tokio::main]
async fn main() {
    let mut is_running = true;
    let mut server = server_tools::ServerApi::new(SERVER_URL);

    println!("Welcome to cheeter peeper");
    println!("The Super Handy AI Negation tool");
    println!("By running this program you agree to the terms specified");
    
    fs::create_dir_all("workspace/").await.unwrap();

    // Step 0: Tesseract
    //      - Check if the command is available
    if !check_if_tesseract_exists(){
        println!("Tesseract is not installed or added to the global path!");
        is_running = false;
    }

    // Step 1: Startup
    //      - Validates the connection with the server
    if !server.check_if_server_is_up().await {
        is_running = false;
    }


    // Step 2: Authenticate with the server (todo)
    //      - Send the username
    //      - Send the course/exam name
    //      - Send the exam password
    //      - Download forbidden tools (todo)
    //      => In the back end check if the user exists and is allowed to start the exam
    if !server.try_authenticate_3_times().await {
        is_running = false;
    }
    


    // Step 3: Setup the heartbeat thread
    //      - Every 5 minutes send a "I am alive signal"
    //      - Log it in the database

    // Step 4: Setup the screenshot thread

    // Step 5: Setup the check "end of exam" program state
    //      - Expect the user to write a string to end the exam so the server knows it has ended
    //          in a correct way

    if is_running {
        println!("Application has started: ");
        println!("Keep the program running in the background ");
        let mut manager = thread_manager::ThreadHandler::new(server.clone());
        manager.setup_and_start_threads();
        manager.stop_threads()
    }
    
    server.send_stop().await;
    
    // Step 6: If an error or ctr+c is detected or the pc shuts down we send the error
    //          to the server as the last heartbeat



    // Step 8: Add the error/disconnect state, locally cache the images and send them later

    println!("Program exited successfully");

   

}

