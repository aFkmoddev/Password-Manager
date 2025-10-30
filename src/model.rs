#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct Credential {
    pub site: String,
    pub username: String,
    pub password: String,
}
