use crate::{default_models_dir, download::ModelDownloader, ModelInfo, ModelRegistry};
use std::collections::HashMap;
use std::path::PathBuf;
use tokio::sync::RwLock;

pub struct ModelManager {
    models_dir: PathBuf,
    cache: RwLock<HashMap<String, ModelInfo>>,
}

impl ModelManager {
    pub fn new() -> Self {
        Self {
            models_dir: default_models_dir(),
            cache: RwLock::new(HashMap::new()),
        }
    }

    pub async fn list_models(&self) -> Vec<ModelInfo> {
        ModelRegistry::whisper_models()
            .into_iter()
            .map(|mut m| {
                m.local_path = self.get_model_path(&m.id);
                m
            })
            .collect()
    }

    pub async fn download<F>(&self, model_id: &str, progress: F) -> crate::Result<ModelInfo>
    where
        F: Fn(u64, u64) + Send + Sync + 'static,
    {
        let model = ModelRegistry::get_model(model_id)
            .ok_or_else(|| crate::Error::NotFound(model_id.to_string()))?;

        let downloader = ModelDownloader::new(self.models_dir.clone());
        let model = downloader.download(&model, progress).await?;

        self.cache
            .write()
            .await
            .insert(model_id.to_string(), model.clone());
        Ok(model)
    }

    pub fn get_model_path(&self, model_id: &str) -> Option<PathBuf> {
        let path = self.models_dir.join(format!("{}.bin", model_id));
        if path.exists() {
            Some(path)
        } else {
            None
        }
    }

    pub async fn is_available(&self, model_id: &str) -> bool {
        self.get_model_path(model_id).is_some()
    }
}

impl Default for ModelManager {
    fn default() -> Self {
        Self::new()
    }
}
