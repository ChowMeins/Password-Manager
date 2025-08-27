use argon2::{password_hash::{rand_core::OsRng, PasswordHasher, SaltString}, Argon2};

pub fn hash_password(password: &str) -> Result<(String, String), String> {
    // Generate a random salt
    let salt = SaltString::generate(&mut OsRng);

    // Configure Argon2 hasher
    let argon2 = Argon2::default();
    // Hash the password using the generated salt
    let password_hash = argon2.hash_password(password.as_bytes(), &salt)
        .expect("Failed to hash password")
        .to_string();
    
    Ok((password_hash, salt.to_string())) // Return the hashed password and salt
}

pub fn hash_password_with_salt(password: &str, salt: String) -> Result<String, String> {
    // Configure Argon2 hasher
    let argon2 = Argon2::default();
    let salt_string = SaltString::from_b64(&salt).expect("Failed to create SaltString");
    // Hash the password using the provided salt
    let password_hash = argon2.hash_password(password.as_bytes(), &salt_string)
        .expect("Failed to hash password")
        .to_string();
    Ok(password_hash) // Return the hashed password
}
/*
pub fn encrypt_password() -> (string, String) {

}

fn decrypt_password() -> Result<(), String> {
    
}
*/