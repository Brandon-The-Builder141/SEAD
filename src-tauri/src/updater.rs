use reqwest::Client;
use serde_json::json;

pub struct UpdateChecker {
    client: Client,
    current_version: String,
}

impl UpdateChecker {
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(10))
                .build()
                .unwrap(),
            current_version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }

    pub async fn check_for_updates(
        &mut self,
        orchestrator_url: &str,
    ) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
        let url = format!("{}/api/updates/check", orchestrator_url);
        
        let payload = json!({
            "current_version": self.current_version,
            "os": std::env::consts::OS,
            "arch": std::env::consts::ARCH,
        });

        match self.client.post(&url).json(&payload).send().await {
            Ok(response) => {
                if response.status().is_success() {
                    let update_info: serde_json::Value = response.json().await?;
                    Ok(update_info)
                } else {
                    Ok(json!({
                        "available": false,
                        "message": "No updates available"
                    }))
                }
            }
            Err(_) => {
                // If orchestrator is unreachable, just return no updates
                Ok(json!({
                    "available": false,
                    "message": "Could not check for updates"
                }))
            }
        }
    }
}

