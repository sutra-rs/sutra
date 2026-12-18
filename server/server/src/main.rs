use crate::api::auth::{get_user_cred, get_user_login_cred, get_user_signup_cred};
use axum::{
    Router,
    extract::Path,
    extract::State,
    routing::{delete, get, post},
};
use db::User;
use tokio::sync::{Mutex, RwLock};
use uuid::{Timestamp, Uuid};

mod api;
mod db;

#[derive(Debug, Clone)]
pub struct AppState {
    db: toasty::Db,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let mut db = db::start_db().await.expect("couldnt connect to the db");
    let state = AppState { db };

    let mut app = Router::new()
        .route("/login", post(get_user_signup_cred))
        .route("/signup", post(get_user_signup_cred))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();

    // now to put into db, do I just get
}

//usually json for api's
