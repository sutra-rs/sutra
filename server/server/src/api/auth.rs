use axum::{
    Json, Router,
    extract::Path,
    extract::State,
    routing::{delete, get, post},
};
use jsonwebtoken::{
    Algorithm, DecodingKey, EncodingKey, Extras, Header, Validation, decode, encode,
};
use serde::{Deserialize, Serialize};
use std::env;
use time::{UtcDateTime, macros::format_description};

use crate::{AppState, db::{User, update_login_time}};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claim {
    sub: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginRequest {
    pub name: String,
    pub email: String,
    pub pass: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginResponse {
    pub secret: String,
}

/*
 * to do next:
 * sign up function
 * -> database to store usernames and passwords and allat
 * add a row for the user in SQLite
 */

#[axum::debug_handler]
pub async fn get_user_signup_cred(
    State(mut state): State<AppState>,
    Json(body): Json<LoginRequest>,
) -> Json<LoginResponse> {
    let jwt_secret = env::var("JWT_SECRET").unwrap();
    let claim = Claim {
        sub: body.name.clone(),
    };
    let token = encode(
        &Header::default(),
        &claim,
        &EncodingKey::from_secret(jwt_secret.as_ref()).unwrap(),
    );
    let hashed_pass = User::get_pass_hash(body.pass);
    let now = time::UtcDateTime::now();
    let format = format_description!("[month]-[day]-[year] | [hour]:[minute]");
    let now_string: String = now.format(&format).unwrap();
    User::create_normie_user(
        &mut state.db,
        body.name,
        body.email,
        hashed_pass.await.unwrap(),
        now_string,
    )
    .await
    .unwrap();
    Json(LoginResponse {
        secret: token.unwrap(),
    })
}

#[axum::debug_handler]
pub async fn get_user_login_cred(
    State(mut state): State<AppState>,
    Json(body): Json<LoginRequest>,
) -> Json<LoginResponse> {
    println!("login req: {}, {}\n", body.name.clone(), body.pass.clone());
    let jwt_secret = env::var("JWT_SECRET").unwrap();
    let claim = Claim {
        sub: body.name.clone(),
    };
    if User::verify_pass(body.pass).await.unwrap() {
        let now = time::UtcDateTime::now();
        let format = format_description!("[month]-[day]-[year] | [hour]:[minute]");
        let now_string: String = now.format(&format).unwrap();
        let target = User::filter_by_email("alice@example.com")
            .get(&mut state.db)
            .await;
        update_login_time(&mut state.db, &mut target.unwrap(), now_string).await.unwrap();
    }
    
    let token = encode(
        &Header::default(),
        &claim,
        &EncodingKey::from_secret(jwt_secret.as_ref()).unwrap(),
    );
    Json(LoginResponse {
        secret: token.unwrap(),
    })
}
