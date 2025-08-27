use db::{get_salt, get_user, insert_account, search_account, setup_database, DBConnection};
// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use rusqlite::{params, Connection, Result};
use security::{hash_password, hash_password_with_salt};
use serde::Serialize;
use tauri::{command, State};
use jwt::generate_jtw;

mod db;
mod security;
mod jwt;
#[derive(Serialize)]
struct Source {
    id: i32,
    source: String,
    username: String,
}

fn check_length(str: &str) -> bool {
    if str.trim().is_empty() {
        return false;
    } 
    return true;
}

// Create account
#[command]
fn create_account(username: &str, password: &str, state: State<'_, DBConnection>) -> Result<(), String> {
    println!("{}, {}", username, password);
    // Open the database connection
    let db = state.inner().get_db_connection();
    let conn = db.lock().expect("Failed to lock the database connection.");
    match hash_password(password) {
        Ok((hashed_pwd  , salt)) => {
            match insert_account(username.to_string(), hashed_pwd, salt, &conn) {
                Ok(_) => {
                    println!("Account created successfully with username: {}", username);
                },
                Err(e) => {
                    return Err(e);
                }
            }
        },
        Err(e) => {
            return Err(format!("Error hashing password: {}", e));
        }  
    }
    Ok(())
}
// Login User
#[command]
fn login_account(username: &str, password: &str, state: State<'_, DBConnection>) -> Result<bool, String>{
    let db = state.inner().get_db_connection();
    let conn = db.lock().expect("Failed to lock the database connection.");
    let user_salt = match get_salt(username, &conn) {
        Ok(salt) => {
            println!("Salt: {}", salt);
            salt
        },
        Err(e) => {
            println!("Error retrieving account: {}", e);
            return Err(format!("Invalid login credentials"));
        }
    };
    let login_hashed_password = match hash_password_with_salt(password, user_salt) {
        Ok(hashed_pwd) => {
            println!("Hashed password: {}", hashed_pwd);
            hashed_pwd
        },
        Err(e) => {
            println!("Error hashing password: {}", e);
            return Err(format!("Invalid login credentials"));
        }
    };
    search_account(username, login_hashed_password, &conn)
}
// Add password
#[command]
fn add_password(source: &str, username: &str, password: &str) -> Result<(), String> {
    if check_length(source) == false {
        return Err("Source can not be empty.".to_string());
    }
    if check_length(username) == false {
        return Err("Username can not be empty.".to_string());
    }
    if check_length(password) == false {
        return Err("Password can not be empty.".to_string());
    }
    println!("source: {}, username: {}, password: {}", source, username, password);
    let conn = Connection::open("password_manager.db").map_err(|e| e.to_string())?; // Convert the rusqlite::Error to a String
    conn.execute("
        INSERT INTO passwords (source, username, password) VALUES (?1, ?2, ?3)
    ", params![source, username, password]).map_err(|e| e.to_string())?; // Convert rusqlite::Error to String
    Ok(())
}

// Delete password
#[command]
fn delete_password(source: &str, username: &str) -> Result<(), String> {
    println!("source: {}, username: {}", source, username);
    let conn = Connection::open("password_manager.db").map_err(|e| e.to_string())?; // Convert the rusqlite::Error to a String

    conn.execute("
        DELETE FROM passwords WHERE source = (?1) AND username = (?2)", 
        params![source, username]).map_err(|e| e.to_string())?; // Convert rusqlite::Error to String
    println!("456");
    Ok(())
}

// Show Password
#[command]
fn show_password() -> Result<Vec<Source>, String> {
    let conn = Connection::open("password_manager.db").map_err(|e| e.to_string())?;
    let mut query = conn.prepare("SELECT * FROM passwords").map_err(|e| e.to_string())?;
    let password_iter = query.query_map([], |row| {
        // Map the row to Rust types (adjust column indices based on your table structure)
        let id: i32 = row.get(0)?;  // Assuming first column is an integer ID
        let source: String = row.get(1)?;
        let username: String = row.get(2)?;
        Ok(Source {id, source, username})
    }).map_err(|e| e.to_string())?;
    let mut sources: Vec<Source> = Vec::new();
    for source in password_iter {
        match source {
            Ok(pwd) => {
                println!("ID: {}, Source: {}, Username: {}", pwd.id, pwd.source, pwd.username);
                sources.push(pwd);
            },
            Err(e) => eprintln!("Error reading row: {}", e),
        }
    }
    Ok(sources)
}

#[command]
fn read_db(state: State<'_, DBConnection>) -> Result<Vec<Source>, String> {
    let db = state.inner().get_db_connection();
    let conn = db.lock().map_err(|e| e.to_string())?; // Lock the mutex to get the connection
    let mut query = conn.prepare("SELECT id, source, username FROM passwords").map_err(|e| e.to_string())?;
    let password_iter = query.query_map([], |row| {
        // Map the row to Rust types (adjust column indices based on your table structure)
        let id: i32 = row.get(0)?;  // Assuming first column is an integer ID
        let source: String = row.get(1)?;
        let username: String = row.get(2)?;
        Ok(Source {id, source, username})
    }).map_err(|e| e.to_string())?;
    let mut sources: Vec<Source> = Vec::new();
    for source in password_iter {
        match source {
            Ok(src) => {
                println!("ID: {}, Source: {}, Username: {}", src.id, src.source, src.username);
                sources.push(src);
            },
            Err(e) => {
                println!("Error reading row: {}", e);
            }
        }
    }

    Ok(sources)
}

// Create a JSON Web Token (JWT) for the user
#[command]
fn create_jwt(username: &str, state: State<'_, DBConnection>) -> Result<String, String> {
    let db = state.inner().get_db_connection();
    let conn = db.lock().expect("Failed to lock the database connection.");
    let user_info = get_user(username, &conn);
    let (user_id, username) = match user_info {
        Ok((id, name)) => {
            (id, name)
        },
        Err(e) => {
            println!("Error retrieving user info: {}", e);
            return Err("Failed to retrieve user info".to_string());
        }
    };
    let token = match generate_jtw(user_id, username) {
        Ok(token) => {
            println!("JWT: {}", token);
            token
        },
        Err(e) => {
            println!("Error generating JWT: {}", e);
            return Err("Failed to generate JWT".to_string());
        }
    };
    Ok(token)

}
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let db_conn = DBConnection::new().expect("Failed to create DB connection. Closing program...");
    tauri::Builder::default()
        .manage(db_conn)
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![setup_database, login_account, read_db, create_account, create_jwt, show_password, add_password, delete_password])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
    