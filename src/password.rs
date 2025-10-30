use rand::Rng;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Credential {
    pub site: String,
    pub username: String,
    pub password: String,
    pub category: Option<String>,
    pub notes: Option<String>,
}

pub fn generate_password(length: usize) -> String {
    let charset = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!@#$%^&*()-_=+";
    let mut rng = rand::thread_rng();
    (0..length)
        .map(|_| {
            let idx = rng.gen_range(0..charset.len());
            charset.chars().nth(idx).unwrap()
        })
        .collect()
}
