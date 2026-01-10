use crate::utils::screenshot;
use crate::utils::server_tools::ServerApi;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use tokio::runtime::Runtime;

use crate::utils::i_o;

const SCREEN_SHOT_INTERVAL: Duration = Duration::from_secs(1*60);
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(5*60);

pub struct ThreadHandler {
    is_running: Arc<AtomicBool>,
    threads: Vec<thread::JoinHandle<()>>,
    server_api: ServerApi,
}


impl ThreadHandler {
    pub fn new(api: ServerApi) -> Self {
        Self {
            is_running: Arc::new(AtomicBool::new(true)),
            threads: Vec::new(),
            server_api: api,
        }
    }

    pub fn setup_and_start_threads(&mut self) {
        self.add_heartbeat_thread();
        self.add_monitoring_thread();
        self.add_shutdown_thread();
    }
    fn add_heartbeat_thread(&mut self) {
        let is_running_clone = self.is_running.clone();
        let server_clone = self.server_api.clone();
        self.threads.push(thread::spawn(move || {
            let rt = Runtime::new().unwrap();
            let mut last_run = Instant::now();
            
     

            while is_running_clone.load(Ordering::Relaxed) {
                if last_run.elapsed() >= HEARTBEAT_INTERVAL {
                    rt.block_on(async {
                        server_clone.send_heartbeat().await;
                    });
                    last_run = Instant::now();
                }
            }
        }));
    }

    fn add_monitoring_thread(&mut self) {
        let is_running_clone = self.is_running.clone();
        let server_clone = self.server_api.clone();
        self.threads.push(thread::spawn(move || {
            let rt = Runtime::new().unwrap();
            let mut last_run = Instant::now();
            // let interval = Duration::from_secs(2);

            while is_running_clone.load(Ordering::Relaxed) {
                if last_run.elapsed() >= SCREEN_SHOT_INTERVAL {
                    rt.block_on(async {
                        screenshot::running_screenshot_function(&server_clone).await;
                    });
                    last_run = Instant::now();
                }
            }
        }));
    }
    


    fn add_shutdown_thread(&mut self) {
        let is_running_clone = self.is_running.clone();
        self.threads.push(thread::spawn(move || {
            i_o::ask_user_to_stop();
            is_running_clone.store(false, Ordering::Relaxed);
        }));
    }

    pub fn stop_threads(&mut self) {
        for t in self.threads.drain(..) {
            t.join().expect("TODO: panic message");
        }
    }
}