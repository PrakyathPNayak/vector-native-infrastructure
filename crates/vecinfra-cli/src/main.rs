use clap::{Parser, Subcommand};
use serde_json::{json, Value};

#[derive(Parser)]
#[command(name = "vecinfra-cli", version, about = "VecInfra CLI client")]
struct Cli {
    /// Server base URL
    #[arg(long, default_value = "http://localhost:8080", global = true)]
    server: String,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Check server health
    Health,

    /// Create a new collection
    CreateCollection {
        #[arg(long)]
        name: String,
        #[arg(long)]
        dimensions: usize,
        #[arg(long, default_value = "cosine")]
        metric: String,
        #[arg(long)]
        description: Option<String>,
    },

    /// List all collections
    ListCollections,

    /// Describe a collection
    DescribeCollection {
        #[arg(long)]
        name: String,
    },

    /// Drop a collection
    DropCollection {
        #[arg(long)]
        name: String,
    },

    /// Insert vectors from a JSON file
    Insert {
        #[arg(long)]
        collection: String,
        #[arg(long)]
        file: String,
    },

    /// Search for similar vectors
    Search {
        #[arg(long)]
        collection: String,
        #[arg(long)]
        vector: String,
        #[arg(long, default_value = "5")]
        top_k: usize,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let client = reqwest::Client::new();
    let base = cli.server.trim_end_matches('/');

    match cli.command {
        Commands::Health => {
            let resp = client.get(format!("{base}/health")).send().await?;
            print_response(resp).await?;
        }
        Commands::CreateCollection {
            name,
            dimensions,
            metric,
            description,
        } => {
            let body = json!({
                "name": name,
                "dimensions": dimensions,
                "metric": metric,
                "description": description,
            });
            let resp = client
                .post(format!("{base}/api/v1/collections"))
                .json(&body)
                .send()
                .await?;
            print_response(resp).await?;
        }
        Commands::ListCollections => {
            let resp = client
                .get(format!("{base}/api/v1/collections"))
                .send()
                .await?;
            print_response(resp).await?;
        }
        Commands::DescribeCollection { name } => {
            let encoded = encode_path_segment(&name);
            let resp = client
                .get(format!("{base}/api/v1/collections/{encoded}"))
                .send()
                .await?;
            print_response(resp).await?;
        }
        Commands::DropCollection { name } => {
            let encoded = encode_path_segment(&name);
            let resp = client
                .delete(format!("{base}/api/v1/collections/{encoded}"))
                .send()
                .await?;
            print_response(resp).await?;
        }
        Commands::Insert { collection, file } => {
            let encoded = encode_path_segment(&collection);
            let content = std::fs::read_to_string(&file)?;
            let vectors: Value = serde_json::from_str(&content)?;
            let body = json!({"vectors": vectors});
            let resp = client
                .post(format!("{base}/api/v1/collections/{encoded}/vectors"))
                .json(&body)
                .send()
                .await?;
            print_response(resp).await?;
        }
        Commands::Search {
            collection,
            vector,
            top_k,
        } => {
            let encoded = encode_path_segment(&collection);
            let vec_data: Vec<f32> = serde_json::from_str(&vector)?;
            let body = json!({"vector": vec_data, "top_k": top_k});
            let resp = client
                .post(format!("{base}/api/v1/collections/{encoded}/search"))
                .json(&body)
                .send()
                .await?;
            print_response(resp).await?;
        }
    }

    Ok(())
}

fn encode_path_segment(segment: &str) -> String {
    use std::fmt::Write;
    let mut encoded = String::with_capacity(segment.len());
    for byte in segment.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(byte as char);
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

fn format_response_body(text: &str) -> String {
    match serde_json::from_str::<Value>(text) {
        Ok(body) => serde_json::to_string_pretty(&body).unwrap_or_else(|_| text.to_string()),
        Err(_) => text.to_string(),
    }
}

async fn print_response(resp: reqwest::Response) -> Result<(), Box<dyn std::error::Error>> {
    let status = resp.status();
    let text = resp.text().await?;
    let formatted = format_response_body(&text);
    if status.is_success() {
        println!("{formatted}");
    } else {
        eprintln!("Error ({status}): {formatted}");
        std::process::exit(1);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_path_segment() {
        assert_eq!(encode_path_segment("my-col_1.0~a"), "my-col_1.0~a");
        assert_eq!(encode_path_segment("a b/c?d#e%f"), "a%20b%2Fc%3Fd%23e%25f");
        assert_eq!(encode_path_segment("café"), "caf%C3%A9");
    }

    #[test]
    fn test_format_response_body() {
        let json_out = format_response_body(r#"{"status":"ok"}"#);
        assert_eq!(json_out, "{\n  \"status\": \"ok\"\n}");

        let text_out = format_response_body("Payload too large");
        assert_eq!(text_out, "Payload too large");
    }
}
