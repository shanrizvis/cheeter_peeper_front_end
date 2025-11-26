
use serde::Serialize;

#[derive(Serialize, Debug, Clone)]
pub struct Credentials {
    pub exam_name: String,
    pub exam_password: String,
    pub user_mail: String,
    pub(crate) session_id: String
}

impl Credentials {
    pub fn set_session_id(&mut self, id: String) {
        self.session_id = id
    }
    pub fn get_session_id(&self) -> &String {
        &self.session_id
    }
}