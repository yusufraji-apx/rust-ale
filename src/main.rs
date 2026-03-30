mod config;
mod crypt;
mod types;

use crate::types::Db;
use config::AppConfig;
use crypt::Crypt;
use rocket::State;
use rocket::http;
use rocket::http::Status;
use rocket::response::status::Created;
use rocket::serde::json::Json;
use rocket_db_pools::Connection;
use rocket_db_pools::Database;
use std::sync::OnceLock;
use std::{fs::File, path};
use types::NewUser;
use types::User;

use rocket::routes;
use sqlx::SqlitePool;

#[macro_use]
extern crate rocket;

// Global static for encryption
pub static CRYPT: OnceLock<Crypt> = OnceLock::new();

pub fn get_crypt() -> &'static Crypt {
    CRYPT.get().expect("Crypt was not initialized")
}

#[post("/create", data = "<user>")]
async fn create_user(
    user: Json<NewUser>,
    crypt: &State<Crypt>,
    db: Connection<Db>,
) -> Result<Created<Json<User>>, Status> {
    let user = User::create(user.into_inner(), crypt.inner(), db)
        .await
        .map_err(|_| http::Status::InternalServerError)?;

    Ok(Created::new("/users/create").body(Json(user)))
}

#[get("/read/<id>")]
async fn get_user(id: i64, crypt: &State<Crypt>, db: Connection<Db>) -> Result<Json<User>, Status> {
    let user = User::get_one(id, crypt.inner(), db)
        .await
        .map_err(|_| http::Status::NotFound)?;

    Ok(Json(user))
}

#[get("/list")]
async fn get_users(db: Connection<Db>) -> Result<Json<Vec<User>>, Status> {
    let users = User::get_all(db)
        .await
        .map_err(|_| http::Status::InternalServerError)?;

    Ok(Json(users))
}

async fn init() {
    let db_path = path::Path::new("./db.db");
    if !db_path.exists() {
        let _ = File::create(db_path)
            .inspect_err(|e| eprintln!("Failed to create the database due to:\n{e}"));
    }

    let db = SqlitePool::connect(&db_path.to_string_lossy())
        .await
        .inspect_err(|e| eprintln!("Failed to connect to db due to:\n{e}"))
        .unwrap();
    // Run db migration
    sqlx::migrate!("./migrations")
        .run(&db)
        .await
        .inspect_err(|e| eprintln!("Failed to run sql migration due to:\n{e}"))
        .unwrap();
}

#[launch]
async fn rocket() -> _ {
    init().await;
    let app_config = AppConfig {
        iv_path: "./iv.hex".into(),
        dek_path: "./dek.hex".into(),
    };

    // Setup global encryption (stateless)
    let crypt = Crypt::new(&app_config).unwrap();
    CRYPT.set(crypt.clone()).expect("Failed to set CRYPT");

    rocket::build()
        .attach(Db::init())
        .manage(crypt)
        .mount("/users", routes![create_user, get_user, get_users])
}
