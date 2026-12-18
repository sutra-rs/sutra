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

    #[unique]
    email: String,
}

impl User {
    pub async fn create_normie_user(
        db: &mut toasty::Db,
        name: String,
        email: String,
    ) -> Result<User, Error> {
        let mut new_user = toasty::create!(User {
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

//
// sep fn for sign up, w default meta data
// let's do a builder for User

pub async fn start_db() -> toasty::Result<Db, Error> {
    //idk if toasty::Error was the play here
    let mut db = toasty::Db::builder()
        .models(toasty::models!(crate::*)) // Registers all models in your crate
        .connect("sqlite://database.db") // URL scheme selects the driver
        .await?;
    // 2. Sync your Rust structs with the database tables (useful for setup/dev)
    db.push_schema().await?;
    Ok(db)
}
