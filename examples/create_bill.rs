//! Create a Bill against the sandbox and print the payment URL.
//!
//! ```bash
//! BILLPLZ_API_KEY=... BILLPLZ_COLLECTION_ID=... cargo run --example create_bill
//! ```

use billplz_laravel::{Client, Config, CreateBill};

#[tokio::main]
async fn main() -> Result<(), billplz_laravel::Error> {
    let api_key = std::env::var("BILLPLZ_API_KEY")
        .map_err(|_| billplz_laravel::Error::MissingConfig("BILLPLZ_API_KEY"))?;
    let collection_id = std::env::var("BILLPLZ_COLLECTION_ID")
        .map_err(|_| billplz_laravel::Error::MissingConfig("BILLPLZ_COLLECTION_ID"))?;

    let client = Client::new(
        Config::new(api_key)
            .with_collection_id(collection_id)
            .with_sandbox(true),
    )?;

    let bill = client
        .create_bill(
            &CreateBill::new(
                "user@example.com",
                "User Name",
                200,
                "https://example.com/webhook",
                "Sandbox test bill",
            )
            .redirect_url("https://example.com/callback")
            .reference("Reference", "DEMO-001"),
        )
        .await?;

    println!("bill id:      {}", bill.id.unwrap_or_default());
    println!("payment url:  {}", bill.url.unwrap_or_default());
    println!("state:        {}", bill.state.unwrap_or_default());

    Ok(())
}
