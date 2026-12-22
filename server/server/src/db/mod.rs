use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use toasty::Db;
use toasty::{self, Error};
use tower::util::error::optional::None;

use crate::db;


#[derive(Debug, toasty::Embed)]
enum UserType {
    Admin,
    Normie,
}

#[derive(Debug, toasty::Model)]
pub struct User {
    #[key]
    #[auto]
    id: u64,

    name: String,
    user_type: UserType,
    pass: String,

    #[unique]
    email: String,
}

impl User {
    //unsure if this should be in mod.rs
    // #[axum::debug_handler]
    pub async fn get_pass_hash(plain_pass: String) -> String {
        let argon2 = argon2::Default();
        return argon2.hash_password(password)?.to_string();
    }

    pub async fn verify_pass(plain_pass: String) -> Result<Bool, Err> {
        let parsed_hash = PasswordHash::new(&password_hash)?;
        return Ok(Argon2::default().verify_password(password, &parsed_hash).is_ok());
    }

    pub async fn create_normie_user(
        db: &mut toasty::Db,
        name: String,
        email: String,
        hashed_pass: String,
    ) -> Result<User, Error> {
        let new_user = toasty::create!(User {
            name,
            user_type: UserType::Normie,
            email
        })
        .exec(db)
        .await?;
        println!(
            "created author {:?}; its id was generated for us: {}",
            new_user.name, new_user.id
        );
        Ok(new_user)
    }
}

pub async fn start_db() -> toasty::Result<Db, Error> {
    //idk if toasty::Error was the play here
    let mut db = toasty::Db::builder()
        .models(toasty::models!(crate::*)) // Registers all models in your crate
        .connect("sqlite://database.db") // URL scheme selects the driver
        .await?;
    // 2. Sync your Rust structs with the database tables (useful for setup/dev)
    // db.reset_db().await?;
    // db.push_schema().await?;
    Ok(db)
}
