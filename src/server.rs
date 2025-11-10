use tonic::{transport::Server, Request, Response, Status};
use kvstore::v1::kv_store_server::{KvStore, KvStoreServer};
use kvstore::v1::{SetRequest, SetResponse, GetRequest, GetResponse, DeleteRequest, DeleteResponse};
use std::sync::{Arc, Mutex};
use std::collections::HashMap;

pub mod kvstore {
    tonic::include_proto!("kvstore.v1");
}

#[derive(Default)]
pub struct MyKvStore {
    db: Arc<Mutex<HashMap<String, String>>>,
}

#[tonic::async_trait]
impl KvStore for MyKvStore {
    async fn set(&self, req: Request<SetRequest>) -> Result<Response<SetResponse>, Status> {
        let mut db = self.db.lock().unwrap();
        let r = req.into_inner();
        db.insert(r.key, r.value);
        Ok(Response::new(SetResponse { success: true, message: "Key set".into() }))
    }

    async fn get(&self, req: Request<GetRequest>) -> Result<Response<GetResponse>, Status> {
        let db = self.db.lock().unwrap();
        let r = req.into_inner();
        match db.get(&r.key) {
            Some(value) => Ok(Response::new(GetResponse { value: value.clone(), message: "OK".into() })),
            None => Err(Status::not_found("Key not found")),
        }
    }

    async fn delete(&self, req: Request<DeleteRequest>) -> Result<Response<DeleteResponse>, Status> {
        let mut db = self.db.lock().unwrap();
        let r = req.into_inner();
        if db.remove(&r.key).is_some() {
            Ok(Response::new(DeleteResponse { success: true, message: "Deleted".into() }))
        } else {
            Err(Status::not_found("Key not found"))
        }
    }
}

pub async fn run_server() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "[::1]:50051".parse()?;
    let store = MyKvStore::default();

    println!("🚀 Server listening on {}", addr);
    Server::builder()
        .add_service(KvStoreServer::new(store))
        .serve(addr)
        .await?;

    Ok(())
}
