use crate::db;
use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use toasty::Db;
use toasty::{self, Error};
use tower::util::error::optional::None;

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
    last_login: String,

    #[unique]
    email: String,
}

impl User {
    //unsure if this should be in mod.rs
    // #[axum::debug_handler]
    pub async fn get_pass_hash(plain_pass: String) -> anyhow::Result<String> {
        let argon2 = Argon2::default();
        return Ok(argon2.hash_password(plain_pass.as_bytes())?.to_string());
    }

    //TODO: need to actually use this somehwere lol
    pub async fn verify_pass(plain_pass: String) -> anyhow::Result<bool> {
        let parsed_hash = PasswordHash::new(&plain_pass)?;
        return Ok(Argon2::default()
            .verify_password(plain_pass.as_bytes(), &parsed_hash)
            .is_ok());
    }

    pub async fn create_normie_user(
        db: &mut toasty::Db,
        name: String,
        email: String,
        pass: String,
        last_login: String,
    ) -> Result<User, Error> {
        let new_user = toasty::create!(User {
            name,
            user_type: UserType::Normie,
            email,
            pass,
            last_login,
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
    let db = toasty::Db::builder()
        .models(toasty::models!(crate::*)) // Registers all models in your crate
        .connect("sqlite://database.db") // URL scheme selects the driver
        .await?;
    // 2. Sync your Rust structs with the database tables (useful for setup/dev)
    // db.reset_db().await?;
    db.push_schema().await?;
    Ok(db)
}

//maybe should return db in Result...
pub async fn update_login_time(
    db: &mut Db,
    target: &mut User,
    new_login: String,
) -> toasty::Result<(), Error> {
    println!(
        "Updating {}'s login time to {}",
        target.name,
        new_login.clone()
    );
    toasty::update!(target {
        last_login: new_login
    })
    .exec(db)
    .await?;
    Ok(())
}
