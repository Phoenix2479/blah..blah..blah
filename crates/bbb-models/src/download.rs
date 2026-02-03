use crate::{Error, ModelInfo, Result};
use futures::StreamExt;
use std::path::Path;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

pub struct ModelDownloader {
    client: reqwest::Client,
    models_dir: std::path::PathBuf,
}

impl ModelDownloader {
    pub fn new(models_dir: std::path::PathBuf) -> Self {
        Self {
            client: reqwest::Client::new(),
            models_dir,
        }
    }

    pub async fn download<F>(&self, model: &ModelInfo, progress: F) -> Result<ModelInfo>
    where
        F: Fn(u64, u64) + Send + Sync + 'static,
    {
        let target_path = self.models_dir.join(format!("{}.bin", model.id));
        tokio::fs::create_dir_all(&self.models_dir).await?;

        if target_path.exists() {
            let mut model = model.clone();
            model.local_path = Some(target_path);
            return Ok(model);
        }

        tracing::info!("Downloading model {} from {}", model.id, model.url);
        
        let response = self.client.get(&model.url).send().await?;
        let total_size = response.content_length().unwrap_or(0);
        
        let mut file = File::create(&target_path).await?;
        let mut downloaded: u64 = 0;
        let mut stream = response.bytes_stream();

        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            file.write_all(&chunk).await?;
            downloaded += chunk.len() as u64;
            progress(downloaded, total_size);
        }

        file.flush().await?;
        
        let mut model = model.clone();
        model.local_path = Some(target_path);
        Ok(model)
    }
}
