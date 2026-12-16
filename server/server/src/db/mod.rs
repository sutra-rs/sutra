use toasty::{self, Error};
use toasty::Db;
use tower::util::error::optional::None;

pub async fn start_db() ->  toasty::Result<Db, Error> { //idk if toasty::Error was the play here 
    let mut db = toasty::Db::builder()
            .models(toasty::models!(crate::*)) // Registers all models in your crate
            .connect("sqlite://database.db")        // URL scheme selects the driver
            .await?;
    // 2. Sync your Rust structs with the database tables (useful for setup/dev)
        db.push_schema().await?;
    
    Ok(db)
}
