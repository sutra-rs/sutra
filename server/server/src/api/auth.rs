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

use crate::{AppState, db::User};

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
    User::create_normie_user(&mut state.db, body.name, body.email, hashed_pass.unwrap)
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
    let jwt_secret = env::var("JWT_SECRET").unwrap();
    let claim = Claim {
        sub: body.name.clone(),
    };
    let token = encode(
        &Header::default(),
        &claim,
        &EncodingKey::from_secret(jwt_secret.as_ref()).unwrap(),
    );
    Json(LoginResponse {
        secret: token.unwrap(),
    })
}

#[axum::debug_handler]
pub async fn get_user_login_cred(Json(body): Json<LoginRequest>) -> Json<LoginResponse> {
    let jwt_secret = env::var("JWT_SECRET").unwrap();
    let claim = Claim { sub: body.name };
    let token = encode(
        &Header::default(),
        &claim,
        &EncodingKey::from_secret(jwt_secret.as_ref()).unwrap(),
    );
    Json(LoginResponse {
        secret: token.unwrap(),
    })
}
