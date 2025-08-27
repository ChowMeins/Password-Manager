use std::sync::{Arc, Mutex, MutexGuard};
use rusqlite::{Connection, Result, params};
use tauri::{command, State};
pub struct DBConnection {
    db_connection: Arc<Mutex<Connection>>
}

impl DBConnection {
    pub fn new() -> Result<Self> {
        let conn = Connection::open("password_manager.db")?;
        conn.execute("PRAGMA foreign_keys = ON;", [])?;

        Ok(DBConnection {
            db_connection: Arc::new(Mutex::new(conn)),
        })
    }

    pub fn get_db_connection(&self) -> Arc<Mutex<Connection>> {
        Arc::clone(&self.db_connection)
    }
}

#[command]
pub fn setup_database(state: State<'_, DBConnection>) -> Result<(), String> {
    let db = state.inner().get_db_connection();
    let conn = db.lock().expect("Failed to lock the database connection.");
    // Create the user entries table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS Users (
            user_id                      INTEGER PRIMARY KEY,
            username                TEXT UNIQUE NOT NULL,
            master_hash_password    TEXT NOT NULL,
            salt                    TEXT NOT NULL
        )",
        [],
    ).expect("Failed to create Users table.");
    // Create the password entries table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS Passwords (
            password_id          INTEGER PRIMARY KEY,
            source      TEXT NOT NULL,
            username    TEXT NOT NULL,
            password    TEXT NOT NULL,
            FOREIGN KEY (username) REFERENCES Users(username) ON DELETE CASCADE
        )",
        [], // No parameters in this query
    ).expect("Failed to create Passwords table.");

    Ok(())
}      

// Add username, hash, and salt to the database
#[command]
pub fn insert_account(username: String, master_password_hash: String, salt: String, conn: &MutexGuard<Connection>) -> Result<(), String> {
    println!("{} {} {}", username, master_password_hash, salt);
    let mut insertion = conn.prepare("INSERT INTO Users (username, master_hash_password, salt) VALUES (?1, ?2, ?3)").expect("Failed to prepare insert statement.");
    match insertion.execute(params![username, master_password_hash, salt]) {
        Ok(_) => {
            println!("Account inserted successfully.");
        }, 
        Err(e) => {
            if e.to_string().contains("UNIQUE constraint failed: Users.username") {
                return Err("User already exists.".to_string());
            } else {
                return Err(format!("Failed to insert account: {}", e));
            }
        }
    }
    Ok(())
}
pub fn get_salt(username: &str, conn: &MutexGuard<Connection>) -> Result<String, String> {
    let mut query = conn.prepare("SELECT (salt) FROM Users WHERE username = ?1").expect("Failed to prepare select statement.");
    println!("{}", username);
    let result: Result<String> = query.query_row(params![username], |row| {
        let q_salt: String = row.get(0).expect("Unable to retrieve salt from database.");
        Ok(q_salt)
    });    
    match result {
        Ok(salt) => {
            return Ok(salt);
        },
        Err(e) => {
            return Err(e.to_string());
        }
    }
}
// Search for matching username and hashed password in the db
#[command]
pub fn search_account(username: &str, password: String, conn: &MutexGuard<Connection>) -> Result<bool, String> {
    let mut query = conn.prepare("SELECT username, master_hash_password FROM Users WHERE username = ?1 AND master_hash_password = ?2").expect("Failed to prepare select statement.");
    let result = query.query_row(params![username, password], |row| {
        let q_username: String = row.get(0)?;
        Ok(q_username)
    });

    // Handle result of query in db
    let success = match result {
        Ok(q_username) => {
            println!("Account found: {}", q_username);
            true
        },
        Err(e) => {
            println!("Account not found: {}", e);
            return Err("Invalid login credentials.".to_string());
        }
    };

    Ok(success)
}

pub fn get_user(username: &str, conn: &MutexGuard<Connection>) -> Result<(i64, String), String> {
    println!("Looking for {}...", username);
    let mut query = conn.prepare("SELECT user_id, username FROM Users WHERE username = ?1").expect("Failed to prepare select statement.");
    let result: Result<(i64, String)> = query.query_row(params![username], |row| {
        let q_user_id: i64 = row.get(0).expect("Unable to retrieve user_id from database.");
        let q_username: String = row.get(1).expect("Unable to retrieve username from database.");
        println!("{} {}", q_user_id, q_username);
        Ok((q_user_id, q_username))
    });    
    match result {
        Ok((user_id, username)) => {
            return Ok((user_id, username));
        },
        Err(e) => {
            return Err(format!("Failed to query user: {}", e));
        }
    }
}