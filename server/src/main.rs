use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tonic::{transport::Server, Request, Response, Status};

// Import the generated protobuf code
pub mod timeseries {
    tonic::include_proto!("timeseries");
}

use timeseries::timeseries_server::{Timeseries, TimeseriesServer};
use timeseries::{
    DataPoint, PersistTimeseriesRequest, PersistTimeseriesResponse,
    ReadTimeseriesRequest, ReadTimeseriesResponse,
};

// In-memory storage for timeseries data
type TimeseriesStore = Arc<Mutex<HashMap<String, Vec<DataPoint>>>>;

// Implement the Timeseries service
#[derive(Debug, Clone)]
pub struct MyTimeseries {
    store: TimeseriesStore,
}

impl MyTimeseries {
    fn new() -> Self {
        Self {
            store: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

#[tonic::async_trait]
impl Timeseries for MyTimeseries {
    async fn persist_timeseries(
        &self,
        request: Request<PersistTimeseriesRequest>,
    ) -> Result<Response<PersistTimeseriesResponse>, Status> {
        let req = request.into_inner();
        println!("Persisting timeseries '{}' with {} data points", req.name, req.data_points.len());

        let mut store = self.store.lock().unwrap();
        store.insert(req.name.clone(), req.data_points);

        let reply = PersistTimeseriesResponse {
            success: true,
            message: format!("Successfully persisted timeseries '{}'", req.name),
        };

        Ok(Response::new(reply))
    }

    async fn read_timeseries(
        &self,
        request: Request<ReadTimeseriesRequest>,
    ) -> Result<Response<ReadTimeseriesResponse>, Status> {
        let req = request.into_inner();
        println!("Reading timeseries '{}'", req.name);

        let store = self.store.lock().unwrap();
        
        match store.get(&req.name) {
            Some(data_points) => {
                let reply = ReadTimeseriesResponse {
                    name: req.name.clone(),
                    data_points: data_points.clone(),
                };
                Ok(Response::new(reply))
            }
            None => {
                Err(Status::not_found(format!("Timeseries '{}' not found", req.name)))
            }
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "[::1]:50051".parse()?;
    let timeseries_service = MyTimeseries::new();

    println!("Timeseries gRPC server listening on {}", addr);

    Server::builder()
        .add_service(TimeseriesServer::new(timeseries_service))
        .serve(addr)
        .await?;

    Ok(())
}
