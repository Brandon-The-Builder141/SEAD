use crate::config::NodeConfig;
use chrono::Utc;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Serialize, Deserialize)]
pub struct Orchestrator {
    base_url: String,
    connected: bool,
    last_ping: String,
    #[serde(skip)]
    client: Client,
}

impl Orchestrator {
    pub fn new(base_url: String) -> Self {
        Self {
            base_url,
            connected: false,
            last_ping: "Never".to_string(),
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(10))
                .build()
                .unwrap(),
        }
    }

    pub async fn register(&mut self, config: &NodeConfig) -> Result<(), Box<dyn std::error::Error>> {
        let url = format!("{}/api/nodes/register", self.base_url);
        
        let payload = json!({
            "node_id": config.node_id,
            "cpu_cores": config.cpu_cores,
            "memory_mb": config.memory_mb,
            "gpu_percentage": config.gpu_percentage,
            "os": std::env::consts::OS,
            "arch": std::env::consts::ARCH,
        });

        match self.client.post(&url).json(&payload).send().await {
            Ok(response) => {
                if response.status().is_success() {
                    self.connected = true;
                    self.last_ping = Utc::now().format("%Y-%m-%d %H:%M:%S UTC").to_string();
                    println!("Successfully registered with orchestrator");
                    Ok(())
                } else {
                    self.connected = false;
                    Err(format!("Registration failed: {}", response.status()).into())
                }
            }
            Err(e) => {
                self.connected = false;
                // Don't treat connection errors as fatal - orchestrator might be down
                eprintln!("Could not reach orchestrator: {}", e);
                Ok(())
            }
        }
    }

    pub async fn ping(&mut self, config: &NodeConfig) -> Result<(), Box<dyn std::error::Error>> {
        let url = format!("{}/api/nodes/ping", self.base_url);
        
        let payload = json!({
            "node_id": config.node_id,
        });

        match self.client.post(&url).json(&payload).send().await {
            Ok(response) => {
                if response.status().is_success() {
                    self.connected = true;
                    self.last_ping = Utc::now().format("%Y-%m-%d %H:%M:%S UTC").to_string();
                    Ok(())
                } else {
                    self.connected = false;
                    Err(format!("Ping failed: {}", response.status()).into())
                }
            }
            Err(e) => {
                self.connected = false;
                eprintln!("Ping error: {}", e);
                Ok(())
            }
        }
    }

    pub fn get_status(&self) -> serde_json::Value {
        json!({
            "connected": self.connected,
            "last_ping": self.last_ping,
        })
    }
}

