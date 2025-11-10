use kv::key_value_client::KeyValueClient;
use kv::{SetRequest, GetRequest, DeleteRequest};

pub mod kv {
    tonic::include_proto!("kv");
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = KeyValueClient::connect("http://[::1]:50051").await?;

    // Set key
    let res = client
        .set(SetRequest {
            key: "name".to_string(),
            value: "Deepika".to_string(),
        })
        .await?;
    println!("✅ Set Response: {:?}", res.into_inner());

    // Get key
    match client
        .get(GetRequest {
            key: "name".to_string(),
        })
        .await
    {
        Ok(res) => println!("📥 Get Response: {:?}", res.into_inner()),
        Err(e) => println!("❌ Error: {}", e.message()),
    }

    // Delete key
    match client
        .delete(DeleteRequest {
            key: "name".to_string(),
        })
        .await
    {
        Ok(res) => println!("🗑️ Delete Response: {:?}", res.into_inner()),
        Err(e) => println!("❌ Error: {}", e.message()),
    }

    Ok(())
}
