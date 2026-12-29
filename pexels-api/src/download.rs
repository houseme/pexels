use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use futures_util::{stream, StreamExt};
use reqwest::{header, Client, Response, StatusCode};
use tempfile::NamedTempFile;
use tokio::fs;
use tokio::io::{AsyncWriteExt, BufWriter};
use tokio::sync::Semaphore;

use crate::models::{Photo, Video};
use crate::PexelsError;

/// Picture quality enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageQuality {
    Original,
    Large2x,
    Large,
    Medium,
    Small,
    Portrait,
    Landscape,
    Tiny,
}

/// Video quality enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoQuality {
    HD,
    SD,
    Tiny,
}

/// Bytes received and expected for one file (zero if unknown). Callbacks run inline.
pub type ProgressCallback = fn(current: u64, total: u64);

/// Result type alias
type Result<T> = std::result::Result<T, PexelsError>;

/// Downloads share one concurrency limit, including simultaneous batches.
/// Existing files are replaced only after a complete, nonempty transfer.
pub struct DownloadManager {
    client: Client,
    max_concurrent: usize,
    permits: Semaphore,
}

impl DownloadManager {
    /// Use a 60-second request timeout. A zero concurrency limit means one download.
    pub fn new(max_concurrent: usize) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(60))
            .pool_max_idle_per_host(20)
            .build()
            .unwrap_or_default();
        Self::with_client(client, max_concurrent)
    }

    /// Use a custom HTTP client. A zero concurrency limit means one download.
    pub fn with_client(client: Client, max_concurrent: usize) -> Self {
        let max_concurrent = max_concurrent.clamp(1, Semaphore::MAX_PERMITS);
        Self { client, max_concurrent, permits: Semaphore::new(max_concurrent) }
    }

    /// Download a photo to `photo_<id>.jpg`.
    pub async fn download_photo<P: AsRef<Path>>(
        &self,
        photo: &Photo,
        output_dir: P,
        quality: ImageQuality,
    ) -> Result<PathBuf> {
        let path = output_dir.as_ref().join(format!("photo_{}.jpg", photo.id));
        self.download_file(self.get_photo_url(photo, quality), path, None).await
    }

    /// Download a video to `video_<id>.mp4`. Fall back to another MP4 when needed.
    pub async fn download_video<P: AsRef<Path>>(
        &self,
        video: &Video,
        output_dir: P,
        quality: VideoQuality,
    ) -> Result<PathBuf> {
        let url = video_url(video, quality, true)?;
        let path = output_dir.as_ref().join(format!("video_{}.mp4", video.id));
        self.download_file(url, path, None).await
    }

    /// Download each distinct photo ID once, returning successful paths in input order.
    pub async fn batch_download_photos<P: AsRef<Path>>(
        &self,
        photos: &[Photo],
        output_dir: P,
        quality: ImageQuality,
        progress_callback: Option<ProgressCallback>,
    ) -> Result<Vec<PathBuf>> {
        let output_dir = output_dir.as_ref();
        self.batch(
            photos,
            |photo| (photo.id, Ok(self.get_photo_url(photo, quality))),
            |id| output_dir.join(format!("photo_{id}.jpg")),
            progress_callback,
        )
        .await
    }

    /// Download distinct video IDs with the requested quality, returning successes in input order.
    pub async fn batch_download_videos<P: AsRef<Path>>(
        &self,
        videos: &[Video],
        output_dir: P,
        quality: VideoQuality,
        progress_callback: Option<ProgressCallback>,
    ) -> Result<Vec<PathBuf>> {
        let output_dir = output_dir.as_ref();
        self.batch(
            videos,
            |video| (video.id, video_url(video, quality, false)),
            |id| output_dir.join(format!("video_{id}.mp4")),
            progress_callback,
        )
        .await
    }

    async fn batch<T>(
        &self,
        items: &[T],
        job: impl Fn(&T) -> (u64, Result<&str>),
        path: impl Fn(u64) -> PathBuf,
        progress: Option<ProgressCallback>,
    ) -> Result<Vec<PathBuf>> {
        let mut seen = HashSet::new();
        let jobs = (0..items.len()).filter_map(|index| {
            let (id, url) = job(&items[index]);
            if !seen.insert(id) {
                return None;
            }
            let path = &path;
            Some(async move {
                let result = match url {
                    Ok(url) => self.download_file(url, path(id), progress).await,
                    Err(error) => Err(error),
                };
                (index, id, result)
            })
        });
        let mut pending = stream::iter(jobs).buffer_unordered(self.max_concurrent);
        let mut completed = vec![None; items.len()];
        while let Some((index, id, result)) = pending.next().await {
            match result {
                Ok(path) => completed[index] = Some(path),
                Err(PexelsError::RequestError(error)) => {
                    eprintln!("Download {id} failed: {}", error.without_url());
                }
                Err(error) => eprintln!("Download {id} failed: {error}"),
            }
        }
        Ok(completed.into_iter().flatten().collect())
    }

    async fn download_file(
        &self,
        url: &str,
        path: PathBuf,
        progress: Option<ProgressCallback>,
    ) -> Result<PathBuf> {
        let _permit = self.permits.acquire().await.map_err(|_| PexelsError::AsyncError)?;
        let get = || self.client.get(url).header(header::ACCEPT_ENCODING, "identity");
        let mut response = get().send().await?;
        let mut retried = false;

        // A 200 response to If-Range restarts in a fresh temporary file.
        'restart: loop {
            if response.status() != StatusCode::OK
                || response.headers().contains_key(header::CONTENT_RANGE)
                || !identity_encoding(&response)
            {
                return Err(PexelsError::DownloadError(format!(
                    "Unexpected download response: {}",
                    response.status()
                )));
            }
            let total = response.content_length();
            let dir = path.parent().unwrap_or(Path::new(".")).to_owned();
            let temp = tokio::task::spawn_blocking(move || {
                std::fs::create_dir_all(&dir)?;
                NamedTempFile::new_in(dir)
            })
            .await
            .map_err(|_| PexelsError::AsyncError)??;
            let (file, temporary_path) = temp.into_parts();
            let mut writer = BufWriter::with_capacity(64 * 1024, fs::File::from_std(file));
            let mut received = 0_u64;
            loop {
                let chunk = match response.chunk().await {
                    Ok(Some(chunk)) => chunk,
                    Ok(None) => break,
                    Err(error) if !retried => {
                        retried = true;
                        response = resume(get(), &response, received, total, error).await?;
                        if response.status() == StatusCode::OK {
                            continue 'restart;
                        }
                        continue;
                    }
                    Err(error) => return Err(error.into()),
                };
                received += chunk.len() as u64;
                if total.is_some_and(|n| received > n) {
                    return Err(PexelsError::DownloadError("Excess download data".into()));
                }
                writer.write_all(&chunk).await?;
                if let Some(callback) = progress {
                    std::panic::catch_unwind(|| callback(received, total.unwrap_or(0)))
                        .map_err(|_| PexelsError::AsyncError)?;
                }
            }
            if received == 0 || total.is_some_and(|size| received != size) {
                return Err(PexelsError::DownloadError("Incomplete download".into()));
            }
            writer.flush().await?;
            drop(writer);
            // Commit in the same poll. A detached rename could overwrite a later
            // download after the caller cancelled this one and released its permit.
            temporary_path.persist(&path).map_err(|e| e.error)?;
            return Ok(path);
        }
    }

    fn get_photo_url<'a>(&self, photo: &'a Photo, quality: ImageQuality) -> &'a str {
        match quality {
            ImageQuality::Original => &photo.src.original,
            ImageQuality::Large2x => &photo.src.large2x,
            ImageQuality::Large => &photo.src.large,
            ImageQuality::Medium => &photo.src.medium,
            ImageQuality::Small => &photo.src.small,
            ImageQuality::Portrait => &photo.src.portrait,
            ImageQuality::Landscape => &photo.src.landscape,
            ImageQuality::Tiny => &photo.src.tiny,
        }
    }
}

fn identity_encoding(response: &Response) -> bool {
    response
        .headers()
        .get_all(header::CONTENT_ENCODING)
        .iter()
        .all(|value| value.as_bytes().eq_ignore_ascii_case(b"identity"))
}

// Only join two responses when the origin confirms the exact same representation.
async fn resume(
    request: reqwest::RequestBuilder,
    original: &Response,
    received: u64,
    total: Option<u64>,
    error: reqwest::Error,
) -> Result<Response> {
    let Some(size) = total.filter(|&n| received > 0 && received < n) else {
        return Err(error.into());
    };
    let Some(tag) = original.headers().get(header::ETAG).filter(|tag| {
        let bytes = tag.as_bytes();
        matches!(bytes, [b'"', inner @ .., b'"'] if !inner.contains(&b'"'))
    }) else {
        return Err(error.into());
    };
    let next = request
        .header(header::RANGE, format!("bytes={received}-"))
        .header(header::IF_RANGE, tag.clone())
        .send()
        .await?;
    if next.status() == StatusCode::OK {
        return Ok(next);
    }
    let range = format!("bytes {received}-{}/{size}", size - 1);
    if next.status() != StatusCode::PARTIAL_CONTENT
        || next.url() != original.url()
        || !identity_encoding(&next)
        || next.headers().get(header::CONTENT_RANGE).is_none_or(|value| value != range.as_str())
        || next.headers().get(header::ETAG) != Some(tag)
        || next.content_length().is_some_and(|len| len != size - received)
    {
        return Err(PexelsError::DownloadError("Invalid resume response".into()));
    }
    Ok(next)
}

fn video_url(video: &Video, quality: VideoQuality, fallback: bool) -> Result<&str> {
    let mut files = video.video_files.iter().filter(|file| {
        file.file_type.eq_ignore_ascii_case("video/mp4")
            && !file.quality.eq_ignore_ascii_case("hls")
    });
    let first = files.clone().next();
    files
        .find(|file| match quality {
            VideoQuality::HD => file.quality.eq_ignore_ascii_case("hd"),
            VideoQuality::SD => file.quality.eq_ignore_ascii_case("sd"),
            VideoQuality::Tiny => {
                file.width.is_some_and(|w| w <= 640) || file.height.is_some_and(|h| h <= 360)
            }
        })
        .or(if fallback { first } else { None })
        .map(|file| file.link.as_str())
        .ok_or_else(|| {
            PexelsError::DownloadError(format!("No suitable MP4 for video {}", video.id))
        })
}

#[cfg(test)]
mod tests;
