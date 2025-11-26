use std::io;
use crate::utils::credentials::Credentials;

fn ask_user_input(message: &str) -> String {
    println!("{}", message);
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .unwrap();
    input.trim().to_string()
}


fn validate_user_input(message: &str) -> String {

    // todo check for valid mail
    // can I chain it with an abstract fn, user_input -> validate

    "foo".to_owned()
}


pub fn ask_user_for_data() -> Credentials {
    Credentials {
        exam_name: ask_user_input("Please enter the exam name: "),
        exam_password: ask_user_input("Please enter the exam pass: "),
        user_mail: ask_user_input("Please enter your student mail: "),
        session_id: "".to_string()
    }
}

pub fn ask_user_to_stop(){
    let end_text = "END-MY-SUFFERING";
    println!("To shutdown this program type the following text: ");
    println!("{}", end_text);

    loop {
        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        if input.trim() == end_text {
            break;
        }
    }
}