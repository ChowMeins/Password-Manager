use std::{env, fs::File, io::Write};

use rand::Rng;
use serde::{Deserialize, Serialize};
use jsonwebtoken::{encode, Header, EncodingKey};
use chrono::{Duration, Utc};
use dotenv::dotenv;
use base64::{engine::general_purpose, Engine as _};


#[derive(Serialize, Deserialize, Debug)]
struct Claims {
    user_id: i64,
    username: String,
    iat: i64, // issued at time
    exp: i64, // expiration time
}

impl Claims {
    fn new(user_id: i64, username: String) -> Self {
        let iat = Utc::now().timestamp();
        let exp = iat + Duration::minutes(30).num_seconds(); // Example expiration time (30 minutes from now)
        Claims {
            user_id,
            username,
            iat,
            exp,
        }
    }
}

fn generate_secret_key() -> Result<(), String> {
    // Check if the .env file already exists
    let mut file = match File::create("../.env") {
        Ok(file) => file,
        Err(e) => {
            println!("Error creating .env file: {}", e);
            return Err("Failed to create .env file".to_string());
        }
    };
    // Generate a random secret key
    let mut rng = rand::rng();
    let mut secret_key = Vec::new();
    for _ in 0..32 {
        secret_key.push(rng.random::<u8>());
    }

    // Convert the secret key to a base64 string and write to .env file
    let base64_key = general_purpose::STANDARD.encode(&secret_key);
    writeln!(file, "JWT_SECRET_KEY={}", base64_key).expect("Failed to write to .env file.");
    Ok(())
}

pub fn generate_jtw(user_id: i64, username: String) -> Result<String, String>{
    // Load environment variables from .env file
    dotenv().ok();
    
    // Create body for JWT token
    let claims = Claims::new(user_id, username);

    // Get or generate the encoding key
    let base64_secret_key = match env::var("JWT_SECRET_KEY") {
        Ok(key) => key,
        Err(e) => {
            println!("Error loading secret key: {}", e);
            generate_secret_key().expect("Failed to generate secret key");
            dotenv().ok();
            println!("Variables: {:?}", env::vars());
            env::var("JWT_SECRET_KEY").expect("Failed to retrieve JWT_SECRET_KEY after generating it")
        }
    };

    let decoded_secret_key = general_purpose::STANDARD.decode(base64_secret_key).expect("Failed to decode secret key from base64");
    let encoding_key = EncodingKey::from_secret(&decoded_secret_key);
    // Encode the claims into a JWT token using the encoding key
    let token = encode(&Header::default(), &claims, &encoding_key).unwrap();

    // Decode the JWT token using the decoding key
    Ok(token)
}