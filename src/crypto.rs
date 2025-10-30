use chacha20poly1305::{
    aead::{Aead, KeyInit},
    ChaCha20Poly1305, Nonce,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use rand::RngCore;

pub const NONCE_SIZE: usize = 12;

pub fn encrypt(data: &str, key: &[u8; 32]) -> String {
    let cipher = ChaCha20Poly1305::new(key.into());
    let mut nonce_bytes = [0u8; NONCE_SIZE];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);
    let ciphertext = cipher.encrypt(nonce, data.as_bytes()).expect("encryption failed");
    let mut combined = nonce_bytes.to_vec();
    combined.extend(ciphertext);
    STANDARD.encode(&combined)
}

pub fn decrypt(encoded: &str, key: &[u8; 32]) -> String {
    let data = STANDARD.decode(encoded).expect("Invalid base64");
    let (nonce_bytes, ciphertext) = data.split_at(NONCE_SIZE);
    let cipher = ChaCha20Poly1305::new(key.into());
    let nonce = Nonce::from_slice(nonce_bytes);
    let plaintext = cipher.decrypt(nonce, ciphertext).expect("decryption failed");
    String::from_utf8(plaintext).expect("Invalid UTF-8")
}

// تابع ساده تولید پسورد
pub fn generate_password(len: usize) -> String {
    use rand::{distributions::Alphanumeric, Rng};
    let mut rng = rand::thread_rng();
    (0..len).map(|_| rng.sample(Alphanumeric) as char).collect()
}
