use crate::{ModelInfo, Result};
use futures::StreamExt;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

pub struct ModelDownloader {
    client: reqwest::Client,
    models_dir: PathBuf,
}

impl ModelDownloader {
    pub fn new(models_dir: PathBuf) -> Self {
        Self {
            client: reqwest::Client::new(),
            models_dir,
        }
    }

    /// Path to the `.sha256` sidecar file for a given model binary
    fn checksum_path(model_path: &Path) -> PathBuf {
        model_path.with_extension("bin.sha256")
    }

    /// Read a cached checksum from a `.sha256` sidecar file
    async fn read_cached_checksum(sidecar: &Path) -> Option<String> {
        tokio::fs::read_to_string(sidecar)
            .await
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| s.len() == 64) // SHA-256 hex is always 64 chars
    }

    /// Write a checksum to a `.sha256` sidecar file
    async fn write_cached_checksum(
        sidecar: &Path,
        hash: &str,
    ) -> std::result::Result<(), std::io::Error> {
        tokio::fs::write(sidecar, format!("{}\n", hash)).await
    }

    pub async fn download<F>(&self, model: &ModelInfo, progress: F) -> Result<ModelInfo>
    where
        F: Fn(u64, u64) + Send + Sync + 'static,
    {
        let target_path = self.models_dir.join(format!("{}.bin", model.id));
        let sidecar_path = Self::checksum_path(&target_path);
        tokio::fs::create_dir_all(&self.models_dir).await?;

        // If file exists, try to verify against known or cached checksum
        if target_path.exists() {
            if model.has_checksum() {
                // Verify against the known checksum from the registry
                if let Ok(true) = Self::verify_checksum(&target_path, &model.checksum).await {
                    let mut model = model.clone();
                    model.local_path = Some(target_path);
                    return Ok(model);
                }
                tracing::warn!(
                    "Existing file for {} failed checksum, re-downloading",
                    model.id
                );
            } else if let Some(cached) = Self::read_cached_checksum(&sidecar_path).await {
                // No registry checksum, but we have a cached one from a previous download
                if let Ok(true) = Self::verify_checksum(&target_path, &cached).await {
                    tracing::info!(
                        "Model {} verified against cached checksum (no registry checksum available)",
                        model.id
                    );
                    let mut model = model.clone();
                    model.local_path = Some(target_path);
                    return Ok(model);
                }
                tracing::warn!(
                    "Existing file for {} failed cached checksum, re-downloading",
                    model.id
                );
            } else {
                tracing::warn!(
                    "Model {} has no checksum in registry and no cached checksum — integrity unverified",
                    model.id
                );
                let mut model = model.clone();
                model.local_path = Some(target_path);
                return Ok(model);
            }
        }

        tracing::info!("Downloading model {} from {}", model.id, model.url);

        let response = self.client.get(&model.url).send().await?;
        let total_size = response.content_length().unwrap_or(0);

        let temp_path = target_path.with_extension("bin.part");
        let mut file = File::create(&temp_path).await?;
        let mut downloaded: u64 = 0;
        let mut hasher = Sha256::new();
        let mut stream = response.bytes_stream();

        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            file.write_all(&chunk).await?;
            hasher.update(&chunk);
            downloaded += chunk.len() as u64;
            progress(downloaded, total_size);
        }

        file.flush().await?;
        drop(file);

        // Always compute the hash
        let hash = hex::encode(hasher.finalize());

        if model.has_checksum() {
            // Verify against registry checksum
            if hash != model.checksum {
                let _ = tokio::fs::remove_file(&temp_path).await;
                tracing::error!(
                    "Checksum mismatch for {}: expected {}, got {}",
                    model.id,
                    model.checksum,
                    hash
                );
                return Err(crate::Error::ChecksumFailed);
            }
            tracing::info!("Checksum verified for {}", model.id);
        } else {
            // No registry checksum — cache the computed hash for future verification
            tracing::warn!(
                "Model {} has no registry checksum. Computed SHA-256: {}. \
                 Writing to sidecar for future verification.",
                model.id,
                hash
            );
            if let Err(e) = Self::write_cached_checksum(&sidecar_path, &hash).await {
                tracing::warn!("Failed to write checksum sidecar for {}: {}", model.id, e);
            }
        }

        // Move temp file to final location
        tokio::fs::rename(&temp_path, &target_path).await?;

        let mut model = model.clone();
        model.local_path = Some(target_path);
        Ok(model)
    }

    /// Verify the SHA-256 checksum of a file on disk
    pub async fn verify_checksum(
        path: &Path,
        expected: &str,
    ) -> std::result::Result<bool, std::io::Error> {
        use tokio::io::AsyncReadExt;

        let mut file = File::open(path).await?;
        let mut hasher = Sha256::new();
        let mut buf = vec![0u8; 8192];
        loop {
            let n = file.read(&mut buf).await?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
        }
        let hash = hex::encode(hasher.finalize());
        Ok(hash == expected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ModelRegistry;

    #[test]
    fn test_has_checksum_empty() {
        let model = ModelRegistry::get_model("whisper-base").unwrap();
        assert!(
            !model.has_checksum(),
            "Current models should have empty checksums"
        );
    }

    #[test]
    fn test_has_checksum_nonempty() {
        let mut model = ModelRegistry::get_model("whisper-base").unwrap();
        model.checksum = "abc123def456".to_string();
        assert!(model.has_checksum());
    }

    #[tokio::test]
    async fn test_checksum_sidecar_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let sidecar = dir.path().join("test-model.bin.sha256");
        let hash = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

        // Write
        ModelDownloader::write_cached_checksum(&sidecar, hash)
            .await
            .unwrap();

        // Read back
        let read = ModelDownloader::read_cached_checksum(&sidecar).await;
        assert_eq!(read, Some(hash.to_string()));
    }

    #[tokio::test]
    async fn test_cached_checksum_rejects_invalid() {
        let dir = tempfile::tempdir().unwrap();
        let sidecar = dir.path().join("bad.sha256");

        // Write something that's not a valid SHA-256 hex
        tokio::fs::write(&sidecar, "not-a-hash\n").await.unwrap();

        let read = ModelDownloader::read_cached_checksum(&sidecar).await;
        assert_eq!(read, None, "Should reject non-64-char strings");
    }

    #[test]
    fn test_model_info_has_checksum_all_empty() {
        for model in ModelRegistry::all_models() {
            assert!(
                !model.has_checksum(),
                "Model {} unexpectedly has a checksum set",
                model.id
            );
        }
    }

    #[test]
    fn test_checksum_path() {
        let model_path = PathBuf::from("/tmp/models/whisper-base.bin");
        let sidecar = ModelDownloader::checksum_path(&model_path);
        assert_eq!(
            sidecar,
            PathBuf::from("/tmp/models/whisper-base.bin.sha256")
        );
    }
}
