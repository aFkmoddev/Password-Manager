# 🔐 Password Manager

A lightweight, modern password manager with a clean and minimal UI, securely encrypting your data using **ChaCha20-Poly1305**.

---

## 📸 Screenshots

### 🔑 Login (Master Key)
![Login Screen](https://raw.githubusercontent.com/aFkmoddev/Password-Manager/refs/heads/main/pi/pass1.PNG)
- Enter your **32-character Master Key** to unlock the database.  
- The key must be **exactly 32 ASCII characters**.  
- This key is required to decrypt all saved passwords.

### 🗂 Dashboard / Add Credential
![Dashboard](https://raw.githubusercontent.com/aFkmoddev/Password-Manager/refs/heads/main/pi/pass2.PNG)
- Fields: `Site`, `Username`, `Password`, `Category` (optional), `Notes` (optional).  
- Use **Generate** to create a strong password.  
- Use **Copy** to quickly copy a password.  
- Use **Delete** to remove an entry.  
- All data is encrypted using your 32-character Master Key.

---

## 🚀 How to Run

### Using the prebuilt exe
1. Take the exe from `target/release/pass.exe`.  
2. Run it by double-clicking or from the terminal:

```powershell
.\pass.exe
