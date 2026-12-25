use futures_util::StreamExt;
use reqwest::Client;
use serde::Serialize;
use sha1::{Digest, Sha1};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;
use tokio::io::AsyncWriteExt;
use tokio::sync::{broadcast, Semaphore};

#[derive(Debug, Clone, Serialize)]
pub struct ProgressEvent {
    pub kind: String, // "status" | "progress" | "log" | "done" | "error"
    pub message: String,
    pub percent: f64,
    pub speed_mbps: f64,
    pub completed: usize,
    pub total: usize,
}

#[derive(Debug, Clone)]
pub struct DownloadTask {
    pub url: String,
    pub dest: PathBuf,
    pub sha1: Option<String>,
    pub size: Option<u64>,
}

pub fn build_http_client() -> Client {
    Client::builder()
        .user_agent("dpLauncher/7.0 (Rust; Fast Minecraft Launcher)")
        .pool_max_idle_per_host(32)
        .tcp_nodelay(true)
        .connect_timeout(std::time::Duration::from_secs(15))
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .expect("Failed to build HTTP client")
}

pub fn verify_sha1(path: &Path, expected: &str) -> bool {
    let Ok(mut file) = fs::File::open(path) else {
        return false;
    };
    let mut hasher = Sha1::new();
    if std::io::copy(&mut file, &mut hasher).is_err() {
        return false;
    }
    let hash = hex::encode(hasher.finalize());
    hash.eq_ignore_ascii_case(expected)
}

pub async fn download_file_with_retry(
    client: &Client,
    url: &str,
    dest: &Path,
    expected_sha1: Option<&str>,
    bytes_counter: Option<&Arc<AtomicU64>>,
) -> Result<(), String> {
    if dest.exists() {
        if let Some(sha) = expected_sha1 {
            if verify_sha1(dest, sha) {
                return Ok(());
            }
        } else if fs::metadata(dest).map(|m| m.len() > 0).unwrap_or(false) {
            return Ok(());
        }
    }

    if let Some(parent) = dest.parent() {
        let _ = fs::create_dir_all(parent);
    }

    let tmp = dest.with_extension("part");
    let mut last_err = String::new();

    for attempt in 0..3 {
        if attempt > 0 {
            tokio::time::sleep(std::time::Duration::from_millis(350 * attempt as u64)).await;
        }
        match client.get(url).send().await {
            Ok(resp) => {
                if !resp.status().is_success() {
                    last_err = format!("HTTP {} for {}", resp.status(), url);
                    continue;
                }
                let mut file = match tokio::fs::File::create(&tmp).await {
                    Ok(f) => f,
                    Err(e) => {
                        last_err = format!("Create file failed: {}", e);
                        continue;
                    }
                };
                let mut hasher = Sha1::new();
                let mut stream = resp.bytes_stream();
                let mut stream_ok = true;
                while let Some(chunk_res) = stream.next().await {
                    match chunk_res {
                        Ok(chunk) => {
                            if let Some(sha) = expected_sha1 {
                                let _ = sha;
                                hasher.update(&chunk);
                            }
                            if let Err(e) = file.write_all(&chunk).await {
                                last_err = format!("Write failed: {}", e);
                                stream_ok = false;
                                break;
                            }
                            if let Some(counter) = bytes_counter {
                                counter.fetch_add(chunk.len() as u64, Ordering::Relaxed);
                            }
                        }
                        Err(e) => {
                            last_err = format!("Stream error: {}", e);
                            stream_ok = false;
                            break;
                        }
                    }
                }
                if !stream_ok {
                    let _ = tokio::fs::remove_file(&tmp).await;
                    continue;
                }
                let _ = file.flush().await;
                drop(file);

                if let Some(expected) = expected_sha1 {
                    let actual = hex::encode(hasher.finalize());
                    if !actual.eq_ignore_ascii_case(expected) {
                        last_err = format!("SHA1 mismatch for {} (expected {}, got {})", url, expected, actual);
                        let _ = tokio::fs::remove_file(&tmp).await;
                        continue;
                    }
                }

                if dest.exists() {
                    let _ = fs::remove_file(dest);
                }
                if let Err(e) = fs::rename(&tmp, dest) {
                    if let Err(e2) = fs::copy(&tmp, dest) {
                        last_err = format!("Rename/copy failed: {} / {}", e, e2);
                        continue;
                    }
                    let _ = fs::remove_file(&tmp);
                }
                return Ok(());
            }
            Err(e) => {
                last_err = format!("Request error for {}: {}", url, e);
            }
        }
    }

    Err(last_err)
}

/// Blazing-fast parallel batch downloader (32 concurrent HTTP/2 streams)
pub async fn download_batch_parallel(
    client: Client,
    tasks: Vec<DownloadTask>,
    label: &str,
    concurrency: usize,
    tx: broadcast::Sender<ProgressEvent>,
    base_percent: f64,
    span_percent: f64,
) -> Result<(), String> {
    let total = tasks.len();
    if total == 0 {
        return Ok(());
    }

    let sem = Arc::new(Semaphore::new(concurrency.max(1)));
    let completed = Arc::new(AtomicUsize::new(0));
    let bytes_dl = Arc::new(AtomicU64::new(0));
    let started = Instant::now();
    let label_owned = label.to_string();

    let mut handles = Vec::with_capacity(total);

    for task in tasks {
        let permit = sem.clone().acquire_owned().await.map_err(|e| e.to_string())?;
        let client_c = client.clone();
        let completed_c = completed.clone();
        let bytes_c = bytes_dl.clone();
        let tx_c = tx.clone();
        let label_c = label_owned.clone();

        handles.push(tokio::spawn(async move {
            let _permit = permit;
            let res = download_file_with_retry(
                &client_c,
                &task.url,
                &task.dest,
                task.sha1.as_deref(),
                Some(&bytes_c),
            )
            .await;

            let done = completed_c.fetch_add(1, Ordering::Relaxed) + 1;
            if done == total || done % 8 == 0 || total <= 25 {
                let elapsed = started.elapsed().as_secs_f64().max(0.05);
                let mbps = (bytes_c.load(Ordering::Relaxed) as f64) / (1024.0 * 1024.0) / elapsed;
                let pct = base_percent + (done as f64 / total as f64) * span_percent;
                let _ = tx_c.send(ProgressEvent {
                    kind: "progress".to_string(),
                    message: format!("{} ({}/{})", label_c, done, total),
                    percent: pct.min(99.0),
                    speed_mbps: (mbps * 10.0).round() / 10.0,
                    completed: done,
                    total,
                });
            }
            res
        }));
    }

    let mut errors = Vec::new();
    for h in handles {
        match h.await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => errors.push(e),
            Err(e) => errors.push(e.to_string()),
        }
    }

    if !errors.is_empty() {
        let sample: Vec<String> = errors.into_iter().take(3).collect();
        return Err(format!("Some downloads failed: {}", sample.join(" | ")));
    }
    Ok(())
}
