use std::io::{self, Write};
use timeseries::timeseries_client::TimeseriesClient;
use timeseries::{DataPoint, PersistTimeseriesRequest, ReadTimeseriesRequest, Value};

// Import the generated protobuf code
pub mod timeseries {
    tonic::include_proto!("timeseries");
}

fn format_value(value: &Option<Value>) -> String {
    match value {
        Some(v) => {
            if let Some(num) = v.numeric_value {
                format!("Numeric: {}", num)
            } else if let Some(discrete) = v.discrete_value {
                format!("Discrete: {}", discrete)
            } else if let Some(text) = &v.text_value {
                format!("Text: '{}'", text)
            } else {
                "No value set".to_string()
            }
        }
        None => "None".to_string(),
    }
}

fn read_line() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn prompt(message: &str) -> String {
    print!("{}", message);
    io::stdout().flush().unwrap();
    read_line()
}

async fn persist_timeseries_interactive(client: &mut TimeseriesClient<tonic::transport::Channel>) -> Result<(), Box<dyn std::error::Error>> {
    println!("\n=== Persist Timeseries ===");
    
    let name = prompt("Enter timeseries name: ");
    if name.is_empty() {
        println!("Error: Name cannot be empty");
        return Ok(());
    }

    let mut data_points = Vec::new();
    
    loop {
        println!("\n--- Add Data Point ---");
        
        // Ask for value type
        println!("Select value type:");
        println!("  1. Numeric (double)");
        println!("  2. Discrete (integer)");
        println!("  3. Text (string)");
        println!("  4. Skip (no value)");
        let value_type = prompt("Enter choice (1-4): ");
        
        let value = match value_type.as_str() {
            "1" => {
                let input = prompt("Enter numeric value: ");
                match input.parse::<f64>() {
                    Ok(num) => Some(Value {
                        numeric_value: Some(num),
                        discrete_value: None,
                        text_value: None,
                    }),
                    Err(_) => {
                        println!("Invalid number, skipping value");
                        None
                    }
                }
            }
            "2" => {
                let input = prompt("Enter discrete value (integer): ");
                match input.parse::<i64>() {
                    Ok(num) => Some(Value {
                        numeric_value: None,
                        discrete_value: Some(num),
                        text_value: None,
                    }),
                    Err(_) => {
                        println!("Invalid integer, skipping value");
                        None
                    }
                }
            }
            "3" => {
                let text = prompt("Enter text value: ");
                if !text.is_empty() {
                    Some(Value {
                        numeric_value: None,
                        discrete_value: None,
                        text_value: Some(text),
                    })
                } else {
                    None
                }
            }
            _ => None,
        };
        
        // Ask for timestamp (use current time as default)
        let timestamp = Some(prost_types::Timestamp {
            seconds: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs() as i64,
            nanos: 0,
        });
        
        // Ask for quality
        let quality_input = prompt("Enter quality (0-100, default 100): ");
        let quality = if quality_input.is_empty() {
            100
        } else {
            quality_input.parse::<i32>().unwrap_or(100).clamp(0, 100)
        };
        
        data_points.push(DataPoint {
            value,
            timestamp,
            quality,
        });
        
        let add_more = prompt("\nAdd another data point? (y/n): ");
        if !add_more.to_lowercase().starts_with('y') {
            break;
        }
    }
    
    if data_points.is_empty() {
        println!("No data points added, cancelling.");
        return Ok(());
    }
    
    println!("\nSending {} data point(s) to server...", data_points.len());
    
    let request = tonic::Request::new(PersistTimeseriesRequest {
        name: name.clone(),
        data_points,
    });
    
    match client.persist_timeseries(request).await {
        Ok(response) => {
            let reply = response.into_inner();
            println!("✓ Success: {}", reply.message);
        }
        Err(e) => {
            println!("✗ Error: {}", e.message());
        }
    }
    
    Ok(())
}

async fn read_timeseries_interactive(client: &mut TimeseriesClient<tonic::transport::Channel>) -> Result<(), Box<dyn std::error::Error>> {
    println!("\n=== Read Timeseries ===");
    
    let name = prompt("Enter timeseries name: ");
    if name.is_empty() {
        println!("Error: Name cannot be empty");
        return Ok(());
    }
    
    let request = tonic::Request::new(ReadTimeseriesRequest {
        name: name.clone(),
    });
    
    match client.read_timeseries(request).await {
        Ok(response) => {
            let read_data = response.into_inner();
            println!("\n✓ Timeseries '{}' found with {} data point(s):", read_data.name, read_data.data_points.len());
            println!("{}", "-".repeat(80));
            
            for (i, dp) in read_data.data_points.iter().enumerate() {
                let value_str = format_value(&dp.value);
                let timestamp = dp.timestamp.as_ref().map(|t| t.seconds).unwrap_or(0);
                let datetime = chrono::DateTime::from_timestamp(timestamp, 0)
                    .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
                    .unwrap_or_else(|| format!("timestamp: {}", timestamp));
                
                println!("[{}] Value: {:<25} Time: {}  Quality: {}", 
                    i, value_str, datetime, dp.quality);
            }
            println!("{}", "-".repeat(80));
        }
        Err(e) => {
            println!("✗ Error: {}", e.message());
        }
    }
    
    Ok(())
}

fn show_menu() {
    println!("\n╔════════════════════════════════════════╗");
    println!("║     Timeseries gRPC Client Menu        ║");
    println!("╠════════════════════════════════════════╣");
    println!("║  1. Persist Timeseries                 ║");
    println!("║  2. Read Timeseries                    ║");
    println!("║  3. Exit                               ║");
    println!("╚════════════════════════════════════════╝");
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Connecting to gRPC server at [::1]:50051...");
    
    // Connect to the server
    let mut client = TimeseriesClient::connect("http://[::1]:50051").await?;
    println!("✓ Connected successfully!\n");

    loop {
        show_menu();
        let choice = prompt("Enter your choice (1-3): ");
        
        match choice.as_str() {
            "1" => {
                if let Err(e) = persist_timeseries_interactive(&mut client).await {
                    println!("Error: {}", e);
                }
            }
            "2" => {
                if let Err(e) = read_timeseries_interactive(&mut client).await {
                    println!("Error: {}", e);
                }
            }
            "3" => {
                println!("\nGoodbye!");
                break;
            }
            _ => {
                println!("Invalid choice. Please enter 1, 2, or 3.");
            }
        }
    }

    Ok(())
}
