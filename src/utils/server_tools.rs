use std::time::Duration;
use reqwest::{multipart, Client};
use serde::Deserialize;
use crate::utils::credentials::Credentials;
use crate::utils::i_o::ask_user_for_data;

#[derive(Deserialize, Debug)]
struct AuthResponse {
    message: String,
    id: Option<String>,
}

#[derive(Clone)]
pub struct ServerApi {
    client: Client,
    url: String,
    credentials: Credentials,
}


impl ServerApi {
    pub fn new(server_url: &str) -> Self {
        Self {
            client: Client::new(),
            url: server_url.to_owned(),
            credentials: Credentials {
                exam_name: "".to_string(),
                exam_password: "".to_string(),
                user_mail: "".to_string(),
                session_id: "".to_string(),
            },
        }
    }

    pub fn get_name(&self) -> String {
        self.credentials.user_mail.clone()
    }

    pub async fn send_to_server(&self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        let id = self.credentials.get_session_id().clone();
        //println!("Sending id: {}", id);
        let form = multipart::Form::new()
            .text("userId", id)
            .file("file", path)
            .await.unwrap();

        let response = self.client
            .post(format!("{}/{}", &self.url, "caught"))
            .multipart(form)
            .send()
            .await?;

        //println!("Server response: {}", response.text().await?);
        Ok(())
    }

    pub async fn check_if_server_is_up(&self) -> bool {
        // todo: this client builder is redundant but the timeout is needed
        let client = Client::builder()
            .timeout(Duration::from_secs(2))
            .build()
            .unwrap();

        match client.get(&self.url).send().await {
            Ok(_) => true,
            Err(_) => {
                println!("Connection with server could not be established!");
                false
            }
        }
    }

    async fn authenticate_to_server(&self, credentials: &Credentials) -> Result<Option<String>, reqwest::Error> {
        let res = self.client
            .post(format!("{}/{}", &self.url, "authenticate"))
            .json(&credentials)
            .send()
            .await?;


        if res.status().is_success() {
            let body: AuthResponse = res.json().await?;
            Ok(body.id)
        } else {
            Ok(None)
        }
    }

    pub async fn try_authenticate_3_times(&mut self) -> bool {
        for _ in 0..3 {
            let credentials = ask_user_for_data();
            match self.authenticate_to_server(&credentials).await {
                Ok(Some(id)) => {
                    //println!("Got id: {}", id);
                    self.credentials = credentials;
                    self.credentials.set_session_id(id);
                    return true;
                }
                Ok(None) => {
                    println!("Wrong credentials, try again: ");
                }
                Err(e) => {
                    println!("Error: {}", e);
                    return false;
                }
            }
        }
        false
    }


    pub async fn send_heartbeat(&self) {
        //println!("Sending heartbeat");
        let res = self.client
            .get(format!("{}/{}/{}", &self.url, "heartbeat", &self.credentials.get_session_id()))
            .send()
            .await;

        match res {
            Ok(_) => {} //println!("Heartbeat away!"),
            Err(_) => {
                println!("Connection with server could not be established!");
            }
        }
    }
    
    
    pub async fn send_stop(&self){
        let res = self.client
            .get(format!("{}/{}/{}", &self.url, "stop", &self.credentials.get_session_id()))
            .send()
            .await;
    }
}

