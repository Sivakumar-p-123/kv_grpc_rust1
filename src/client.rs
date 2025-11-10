use kvstore::v1::kv_store_client::KvStoreClient;
use kvstore::v1::{SetRequest, GetRequest};

pub mod kvstore {
    tonic::include_proto!("kvstore.v1");
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = KvStoreClient::connect("http://[::1]:50051").await?;

    client.set(SetRequest { key: "name".into(), value: "Deepika".into() }).await?;
    let resp = client.get(GetRequest { key: "name".into() }).await?;

    println!("Response: {:?}", resp.into_inner());
    Ok(())
}

