use reqwest::{header, Client, RequestBuilder, Response, StatusCode};
use serde::de::DeserializeOwned;
use std::time::Duration;
use url::Url;

use crate::models::{CollectionsPage, MediaPage, Photo, PhotosPage, Video, VideosPage};
use crate::search::{
    CollectionMediaParams, PaginationParams, PopularVideoParams, SearchParams, VideoSearchParams,
};
use crate::PexelsError;

/// Main client for the Pexels API
///
/// This client provides methods to interact with all endpoints of the Pexels API
/// and handles authentication, request building and response parsing.
/// Clones share the connection pool. JSON responses are limited to 16 MiB.
/// Searches require a non-blank query. Page numbers start at 1 and page size is 1–80.
#[derive(Clone)]
pub struct PexelsClient {
    /// API key for authentication with Pexels API
    api_key: String,

    /// HTTP client with connection pooling and configurable timeouts
    client: Client,

    /// Base URL for the Pexels API
    base_url: Result<Url, url::ParseError>,
}

impl PexelsClient {
    /// Creates a new PexelsClient with the provided API key
    ///
    /// # Arguments
    ///
    /// * `api_key` - The Pexels API key
    ///
    /// # Returns
    ///
    /// A new instance of PexelsClient
    ///
    /// # Example
    ///
    /// ```
    /// use pexels_api::PexelsClient;
    ///
    /// let client = PexelsClient::new("your_api_key");
    /// ```
    pub fn new<S: Into<String>>(api_key: S) -> Self {
        Self::with_config(api_key, 30, 10)
    }

    /// Creates a new PexelsClient with custom configuration
    ///
    /// # Arguments
    ///
    /// * `api_key` - The Pexels API key
    /// * `timeout` - Request timeout in seconds
    /// * `max_idle_connections` - Maximum number of idle connections per host
    ///
    /// # Returns
    ///
    /// A new instance of PexelsClient
    pub fn with_config<S: Into<String>>(
        api_key: S,
        timeout: u64,
        max_idle_connections: usize,
    ) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(timeout))
            .pool_max_idle_per_host(max_idle_connections)
            .build()
            .unwrap_or_default();

        Self { api_key: api_key.into(), client, base_url: Url::parse("https://api.pexels.com/v1") }
    }

    /// Sets a custom base URL for the Pexels API
    ///
    /// # Arguments
    ///
    /// * `base_url` - The custom base URL
    ///
    /// # Returns
    ///
    /// Self for method chaining
    pub fn with_base_url<S: Into<String>>(mut self, base_url: S) -> Self {
        self.base_url = Url::parse(base_url.into().trim_end_matches('/'));
        self
    }

    /// Search for photos matching the specified query and parameters
    ///
    /// # Arguments
    ///
    /// * `query` - The search query
    /// * `params` - Additional search parameters (pagination, filters, etc.)
    ///
    /// # Returns
    ///
    /// A Result containing the photos search response or an error
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use pexels_api::{PexelsClient, SearchParams,Size};
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = PexelsClient::new("your_api_key");
    ///     let params = SearchParams::new()
    ///         .page(1)
    ///         .per_page(15)
    ///         .size(Size::Large);
    ///
    ///     let photos = client.search_photos("nature", &params).await?;
    ///     println!("Found {} photos", photos.total_results);
    ///     Ok(())
    /// }
    /// ```
    pub async fn search_photos(
        &self,
        query: &str,
        params: &SearchParams,
    ) -> Result<PhotosPage, PexelsError> {
        if query.trim().is_empty() {
            return Err(PexelsError::InvalidParameter("Expected a non-empty query".into()));
        }
        validate_pagination(params.page, params.per_page)?;
        let request = self.get(&["search"])?.query(&[("query", query)]).query(params);
        self.send_request(request, "Search photos", None).await
    }

    /// Fetch curated/featured photos
    ///
    /// # Arguments
    ///
    /// * `params` - Pagination parameters
    ///
    /// # Returns
    ///
    /// A Result containing the curated photos response or an error
    pub async fn curated_photos(
        &self,
        params: &PaginationParams,
    ) -> Result<PhotosPage, PexelsError> {
        validate_pagination(params.page, params.per_page)?;
        let request = self.get(&["curated"])?.query(params);
        self.send_request(request, "Curated photos", None).await
    }

    /// Get a specific photo by its ID
    ///
    /// # Arguments
    ///
    /// * `id` - The photo ID
    ///
    /// # Returns
    ///
    /// A Result containing the photo or an error
    pub async fn get_photo(&self, id: u64) -> Result<Photo, PexelsError> {
        let id = id.to_string();
        let request = self.get(&["photos", &id])?;
        self.send_request(request, "Get photo", Some(("Photo", &id))).await
    }

    /// Search for videos matching the specified query and parameters
    ///
    /// # Arguments
    ///
    /// * `query` - The search query
    /// * `params` - Additional search parameters (pagination, filters, etc.)
    ///
    /// # Returns
    ///
    /// A Result containing the videos search response or an error
    pub async fn search_videos(
        &self,
        query: &str,
        params: &VideoSearchParams,
    ) -> Result<VideosPage, PexelsError> {
        if query.trim().is_empty() {
            return Err(PexelsError::InvalidParameter("Expected a non-empty query".into()));
        }
        validate_pagination(params.page, params.per_page)?;
        let request = self.get(&["videos", "search"])?.query(&[("query", query)]).query(params);
        self.send_request(request, "Search videos", None).await
    }

    /// Fetch popular videos
    ///
    /// # Arguments
    ///
    /// * `params` - Pagination parameters
    ///
    /// # Returns
    ///
    /// A Result containing the popular videos response or an error
    pub async fn popular_videos(
        &self,
        params: &PaginationParams,
    ) -> Result<VideosPage, PexelsError> {
        let params = PopularVideoParams::from_pagination(params);
        self.popular_videos_with_params(&params).await
    }

    /// Fetch popular videos with documented filters.
    ///
    /// # Arguments
    ///
    /// * `params` - Pagination, size and duration filters
    ///
    /// # Returns
    ///
    /// A Result containing the popular videos response or an error
    pub async fn popular_videos_with_params(
        &self,
        params: &PopularVideoParams,
    ) -> Result<VideosPage, PexelsError> {
        if matches!((params.min_duration, params.max_duration), (Some(min), Some(max)) if min > max)
        {
            return Err(PexelsError::InvalidParameter("min_duration exceeds max_duration".into()));
        }
        validate_pagination(params.page, params.per_page)?;
        let request = self.get(&["videos", "popular"])?.query(params);
        self.send_request(request, "Popular videos", None).await
    }

    /// Get a specific video by its ID
    ///
    /// # Arguments
    ///
    /// * `id` - The video ID
    ///
    /// # Returns
    ///
    /// A Result containing the video or an error
    pub async fn get_video(&self, id: u64) -> Result<Video, PexelsError> {
        let id = id.to_string();
        let request = self.get(&["videos", "videos", &id])?;
        self.send_request(request, "Get video", Some(("Video", &id))).await
    }

    /// Get collections list
    ///
    /// # Arguments
    ///
    /// * `params` - Pagination parameters
    ///
    /// # Returns
    ///
    /// A Result containing the collections response or an error
    pub async fn get_collections(
        &self,
        params: &PaginationParams,
    ) -> Result<CollectionsPage, PexelsError> {
        validate_pagination(params.page, params.per_page)?;
        let request = self.get(&["collections"])?.query(params);
        self.send_request(request, "Get collections", None).await
    }

    /// Get featured collections list
    ///
    /// # Arguments
    ///
    /// * `params` - Pagination parameters
    ///
    /// # Returns
    ///
    /// A Result containing the featured collections response or an error
    pub async fn get_featured_collections(
        &self,
        params: &PaginationParams,
    ) -> Result<CollectionsPage, PexelsError> {
        validate_pagination(params.page, params.per_page)?;
        let request = self.get(&["collections", "featured"])?.query(params);
        self.send_request(request, "Get featured collections", None).await
    }

    /// Get collection media items (photos and videos)
    ///
    /// # Arguments
    ///
    /// * `id` - The collection ID
    /// * `params` - Pagination parameters
    ///
    /// # Returns
    ///
    /// A Result containing the media response or an error
    pub async fn get_collection_media(
        &self,
        id: &str,
        params: &PaginationParams,
    ) -> Result<MediaPage, PexelsError> {
        let params = CollectionMediaParams::from_pagination(params);
        self.get_collection_media_with_params(id, &params).await
    }

    /// Get collection media items (photos and videos) with documented filters
    ///
    /// # Arguments
    ///
    /// * `id` - The collection ID
    /// * `params` - Pagination, media type and sort filters
    ///
    /// # Returns
    ///
    /// A Result containing the media response or an error
    pub async fn get_collection_media_with_params(
        &self,
        id: &str,
        params: &CollectionMediaParams,
    ) -> Result<MediaPage, PexelsError> {
        crate::collections::media::validate_id(id)?;
        validate_pagination(params.page, params.per_page)?;
        let request = self.get(&["collections", id])?.query(params);
        self.send_request(request, "Get collection media", Some(("Collection", id))).await
    }

    fn get(&self, segments: &[&str]) -> Result<RequestBuilder, PexelsError> {
        let mut url = self.base_url.clone()?;
        url.path_segments_mut()
            .map_err(|_| PexelsError::InvalidParameter("Expected a base URL".into()))?
            .pop_if_empty()
            .extend(segments);
        Ok(self.client.get(url))
    }

    async fn send_request<T: DeserializeOwned>(
        &self,
        request: RequestBuilder,
        operation: &str,
        resource: Option<(&str, &str)>,
    ) -> Result<T, PexelsError> {
        let response = request.header(header::AUTHORIZATION, &self.api_key).send().await?;
        match (response.status(), resource) {
            (StatusCode::OK, _) => decode_json(response).await,
            (StatusCode::UNAUTHORIZED, _) => Err(PexelsError::AuthError("Invalid API key".into())),
            (StatusCode::TOO_MANY_REQUESTS, _) => Err(PexelsError::RateLimitError),
            (StatusCode::NOT_FOUND, Some((kind, id))) => {
                Err(PexelsError::NotFound(format!("{kind} with ID {id} not found")))
            }
            (status, _) => {
                Err(PexelsError::ApiError(format!("{operation} failed with status: {status}")))
            }
        }
    }
}

fn validate_pagination(page: Option<u32>, per_page: Option<u32>) -> Result<(), PexelsError> {
    if page == Some(0) {
        return Err(PexelsError::InvalidParameter("page must be positive".into()));
    }
    if per_page.is_some_and(|n| !(1..=80).contains(&n)) {
        return Err(PexelsError::InvalidParameter("per_page must be between 1 and 80".into()));
    }
    Ok(())
}

// JSON metadata only. Media downloads stream separately without this cap.
pub(crate) async fn decode_json<T: DeserializeOwned>(
    mut response: Response,
) -> Result<T, PexelsError> {
    const LIMIT: usize = 16 * 1024 * 1024;
    let too_large = || PexelsError::ApiError("JSON response exceeds 16 MiB".into());
    if let Some(length) = response.content_length() {
        if length > LIMIT as u64 {
            return Err(too_large());
        }
        return Ok(serde_json::from_slice(&response.bytes().await?)?);
    }

    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        if chunk.len() > LIMIT - body.len() {
            return Err(too_large());
        }
        body.extend_from_slice(&chunk);
    }
    Ok(serde_json::from_slice(&body)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn invalid_query_or_page_never_reaches_transport() {
        let client = PexelsClient::new("unused").with_base_url("invalid");
        assert!(matches!(
            client.search_photos("  ", &SearchParams::new()).await,
            Err(PexelsError::InvalidParameter(_))
        ));
        assert!(matches!(
            client.search_videos("", &VideoSearchParams::new()).await,
            Err(PexelsError::InvalidParameter(_))
        ));
        assert!(matches!(
            client.curated_photos(&PaginationParams::new().page(0)).await,
            Err(PexelsError::InvalidParameter(_))
        ));
        assert!(matches!(
            client.get_collections(&PaginationParams::new().per_page(81)).await,
            Err(PexelsError::InvalidParameter(_))
        ));
        assert!(matches!(
            client.popular_videos(&PaginationParams::new().per_page(0)).await,
            Err(PexelsError::InvalidParameter(_))
        ));
        assert!(matches!(client.get_photo(42).await, Err(PexelsError::ParseError(_))));
    }

    #[test]
    fn cloned_clients_keep_independent_base_paths_and_escape_collection_ids() {
        let client = PexelsClient::new("unused");
        let mirror = client.clone().with_base_url("https://example.com/prefix/v1/");
        let request = mirror.get(&["collections", "a/b?sort=desc"]).unwrap().build().unwrap();
        assert_eq!(
            request.url().as_str(),
            "https://example.com/prefix/v1/collections/a%2Fb%3Fsort=desc"
        );
        let request =
            client.get(&["curated"]).unwrap().query(&PaginationParams::new()).build().unwrap();
        assert_eq!(request.url().as_str(), "https://api.pexels.com/v1/curated");
    }

    async fn photo_response(headers: &str, body: &[u8]) -> PexelsError {
        use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
        let server = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let client = PexelsClient::new("test")
            .with_base_url(format!("http://{}/proxy/v1/", server.local_addr().unwrap()));
        let reply = async {
            let (mut stream, _) = server.accept().await.unwrap();
            let mut lines = BufReader::new(&mut stream).lines();
            assert_eq!(
                lines.next_line().await.unwrap().unwrap(),
                "GET /proxy/v1/photos/42 HTTP/1.1"
            );
            while let Some(line) = lines.next_line().await.unwrap() {
                if line.is_empty() {
                    break;
                }
            }
            stream
                .write_all(format!("HTTP/1.1 {headers}\r\nConnection: close\r\n\r\n").as_bytes())
                .await
                .unwrap();
            // The client may stop reading as soon as the limit is exceeded.
            let _ = stream.write_all(body).await;
        };
        tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(reply, client.get_photo(42)).1.unwrap_err()
        })
        .await
        .unwrap()
    }

    #[tokio::test]
    async fn errors_are_classified_before_decoding() {
        assert!(matches!(photo_response("401 Unauthorized", b"").await, PexelsError::AuthError(_)));
        assert!(
            matches!(photo_response("404 Not Found", b"").await, PexelsError::NotFound(msg) if msg == "Photo with ID 42 not found")
        );
        assert!(matches!(
            photo_response("429 Too Many Requests", b"").await,
            PexelsError::RateLimitError
        ));
        assert!(
            matches!(photo_response("503 Unavailable", b"").await, PexelsError::ApiError(msg) if msg.contains("503"))
        );
        assert!(matches!(photo_response("200 OK", b"{").await, PexelsError::JsonParseError(_)));
        assert!(matches!(
            photo_response("200 OK\r\nContent-Length: 100", b"{}").await,
            PexelsError::RequestError(_)
        ));
    }

    #[tokio::test]
    async fn oversized_json_is_rejected_with_or_without_a_declared_length() {
        let oversized = 16 * 1024 * 1024 + 1;
        let headers = format!("200 OK\r\nContent-Length: {oversized}");
        for error in [
            photo_response(&headers, b"").await,
            photo_response("200 OK", &vec![b' '; oversized]).await,
        ] {
            assert!(
                matches!(error, PexelsError::ApiError(ref message) if message.contains("16 MiB")),
                "{error:?}"
            );
        }
    }

    #[tokio::test]
    async fn invalid_duration_range_is_rejected_before_sending() {
        let params = PopularVideoParams::new().min_duration(11).max_duration(10);
        let result = PexelsClient::new("unused")
            .with_base_url("invalid")
            .popular_videos_with_params(&params)
            .await;
        assert!(matches!(result, Err(PexelsError::InvalidParameter(_))));
        let request = crate::PopularBuilder::new().min_duration(11).max_duration(10).build();
        assert!(matches!(request.create_uri(), Err(PexelsError::InvalidParameter(_))));
    }

    #[tokio::test]
    #[ignore = "requires PEXELS_API_KEY and live Pexels API access"]
    async fn live_popular_video_and_featured_collection() -> Result<(), PexelsError> {
        dotenvy::dotenv().ok();
        let client = PexelsClient::new(std::env::var("PEXELS_API_KEY")?);
        let videos = client
            .popular_videos_with_params(&PopularVideoParams::new().per_page(1).min_duration(1))
            .await?;
        assert_eq!(videos.videos.len(), 1);
        let video = client.get_video(videos.videos[0].id).await?;
        assert_eq!(video.id, videos.videos[0].id);
        assert!(!video.video_files.is_empty());

        let params = PaginationParams::new().per_page(1);
        let featured = client.get_featured_collections(&params).await?;
        assert_eq!(featured.collections.len(), 1);
        let id = &featured.collections[0].id;
        let media = client.get_collection_media(id, &params).await?;
        assert_eq!(&media.id, id);
        assert!(media.media.len() <= 1);
        Ok(())
    }
}
