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
            let resp = client
                .get(format!("{base}/api/v1/collections/{name}"))
                .send()
                .await?;
            print_response(resp).await?;
        }
        Commands::DropCollection { name } => {
            let resp = client
                .delete(format!("{base}/api/v1/collections/{name}"))
                .send()
                .await?;
            print_response(resp).await?;
        }
        Commands::Insert { collection, file } => {
            let content = std::fs::read_to_string(&file)?;
            let vectors: Value = serde_json::from_str(&content)?;
            let body = json!({"vectors": vectors});
            let resp = client
                .post(format!("{base}/api/v1/collections/{collection}/vectors"))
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
            let vec_data: Vec<f32> = serde_json::from_str(&vector)?;
            let body = json!({"vector": vec_data, "top_k": top_k});
            let resp = client
                .post(format!("{base}/api/v1/collections/{collection}/search"))
                .json(&body)
                .send()
                .await?;
            print_response(resp).await?;
        }
    }

    Ok(())
}

async fn print_response(resp: reqwest::Response) -> Result<(), Box<dyn std::error::Error>> {
    let status = resp.status();
    let body: Value = resp.json().await?;
    let formatted = serde_json::to_string_pretty(&body)?;
    if status.is_success() {
        println!("{formatted}");
    } else {
        eprintln!("Error ({status}): {formatted}");
        std::process::exit(1);
    }
    Ok(())
}
