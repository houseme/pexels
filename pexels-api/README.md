# Pexels API

[![Build](https://github.com/houseme/pexels/actions/workflows/build.yml/badge.svg)](https://github.com/houseme/pexels/actions/workflows/build.yml)
[![crates.io](https://img.shields.io/crates/v/pexels-api.svg)](https://crates.io/crates/pexels-api)
[![docs.rs](https://docs.rs/pexels-api/badge.svg)](https://docs.rs/pexels-api/)
[![Crates.io License](https://img.shields.io/crates/l/pexels-api)](../LICENSE-APACHE)
[![Crates.io](https://img.shields.io/crates/d/pexels-api)](https://crates.io/crates/pexels-api)

Pexels API is a Rust library for interacting with the Pexels API. It allows you to search for photos, videos, and
collections, as well as retrieve individual media items by their ID.

## Features

- Search photos and videos by orientation, size and locale, and filter photos by color
- Browse curated photos and filter popular videos by dimensions and duration
- Retrieve individual photos and videos by ID
- List your collections and filter collection media by type and sort order
- Retrieve featured collections
- Supports asynchronous operations

## Installation

Add the following to your `Cargo.toml`:

```toml
[dependencies]
dotenvy = "0.15.7"
pexels-api = { version = "0.1.0" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

## Usage

Before using the library, make sure to set your Pexels API key in a `.env` file:

```sh
PEXELS_API_KEY=your_api_key_here
```

### Example

Here is a basic example of how to use the library:

```rust
use dotenvy::dotenv;
use pexels_api::{
    CollectionMediaParams, MediaSort, MediaType, PaginationParams, PexelsClient,
    PopularVideoParams, SearchParams, VideoSearchParams,
};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load the environment variables from the .env file
    dotenv().ok();

    // Get the Pexels API key from the environment
    let api_key = env::var("PEXELS_API_KEY")?;

    // Create a new Pexels client
    let client = PexelsClient::new(api_key);

    // Search for photos
    let photos = client
        .search_photos("nature", &SearchParams::new().per_page(10).page(1))
        .await?;
    for photo in photos.photos {
        println!("{:?}", photo);
    }

    let curated = client.curated_photos(&PaginationParams::new().per_page(5)).await?;
    println!("Curated photos on this page: {}", curated.photos.len());

    // Get a photo by ID
    let photo = client.get_photo(10967).await?;
    println!("{:?}", photo);

    // Search for videos
    let videos = client
        .search_videos("nature", &VideoSearchParams::new().per_page(10).page(1))
        .await?;
    for video in videos.videos {
        println!("{:?}", video);
    }

    // Fetch popular videos with documented filters
    let popular_videos = client
        .popular_videos_with_params(
            &PopularVideoParams::new().per_page(10).page(1).min_width(1280).min_duration(5),
        )
        .await?;
    println!("{:?}", popular_videos);

    // Get a video by ID
    // Note: The video ID is just an example. You should replace it with a valid video ID.
    // You can get a video ID by searching for videos or collections.
    // # Example video ID: 25460961
    let video = client.get_video(25460961).await?;
    println!("{:?}", video);

    let mine = client.get_collections(&PaginationParams::new().per_page(5)).await?;
    println!("My collection count: {}", mine.total_results);

    // List featured collections
    let collections = client
        .get_featured_collections(&PaginationParams::new().per_page(10).page(1))
        .await?;
    for collection in &collections.collections {
        println!("{:?}", collection);
    }

    // Fetch collection media with type and sort filters
    let Some(collection) = collections.collections.first() else { return Ok(()) };
    let media_response = client
        .get_collection_media_with_params(
            &collection.id,
            &CollectionMediaParams::new()
                .per_page(10)
                .page(1)
                .media_type(MediaType::Photo)
                .sort(MediaSort::Desc),
        )
        .await?;
    for media in media_response.media {
        println!("{:?}", media);
    }

    Ok(())
}
```

## API Documentation

### PexelsClient

The CLI and examples use `PexelsClient`. Import its response types from `pexels_api::models`.
Match `models::MediaItem::Photo` and `models::MediaItem::Video` when reading a mixed collection.
Video file dimensions, frame rate and size are optional. The original `Pexels` builder API
keeps its numeric fields, using zero for unavailable metadata. Its mixed results use
`pexels_api::CollectionMedia`.

Reuse one client across requests. Cloning it shares the connection pool and keeps the
base URL local to each clone. `PexelsClient` rejects blank search terms, zero page numbers
and page sizes outside 1–80 before sending a request.

Both clients cap each JSON metadata response at 16 MiB, including responses without a
declared length. Larger responses return `PexelsError::ApiError`. Reduce the page size if
necessary. Invalid JSON returns `JsonParseError`, while transport failures return
`RequestError`. This limit does not apply to media downloads.

#### Methods

- `new(api_key: String) -> Self`: Creates a new Pexels client.
- `search_photos(query: &str, params: &SearchParams) -> Result<PhotosPage, PexelsError>`: Searches for photos.
- `curated_photos(params: &PaginationParams) -> Result<PhotosPage, PexelsError>` lists curated photos.
- `get_photo(id: u64) -> Result<Photo, PexelsError>`: Retrieves a photo by its ID.
- `search_videos(query: &str, params: &VideoSearchParams) -> Result<VideosPage, PexelsError>`: Searches for videos.
- `popular_videos_with_params(params: &PopularVideoParams) -> Result<VideosPage, PexelsError>`: Retrieves popular videos with optional size and duration filters.
- `get_video(id: u64) -> Result<Video, PexelsError>`: Retrieves a video by its ID.
- `get_collections(params: &PaginationParams) -> Result<CollectionsPage, PexelsError>`: Retrieves collections.
- `get_featured_collections(params: &PaginationParams) -> Result<CollectionsPage, PexelsError>`: Retrieves featured collections.
- `get_collection_media_with_params(id: &str, params: &CollectionMediaParams) -> Result<MediaPage, PexelsError>`: Retrieves collection media with optional `type` and `sort` filters.

## Downloads

Use `PexelsClient` results directly with a shared `DownloadManager`.

```rust
use pexels_api::{DownloadManager, ImageQuality, PexelsClient, SearchParams};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let client = PexelsClient::new(std::env::var("PEXELS_API_KEY")?);
    let page = client.search_photos("ocean", &SearchParams::new().per_page(10)).await?;
    let downloads = DownloadManager::new(4);
    let files = downloads
        .batch_download_photos(&page.photos, "photos", ImageQuality::Large, None)
        .await?;
    println!("Downloaded {} photos", files.len());
    Ok(())
}
```

- The concurrency limit applies across single files and batches on one manager. Zero selects one.
- Each batch uses the first occurrence of each ID and returns successful paths in input order.
  Individual failures are logged and omitted. An empty result can mean every file failed.
- Video batches require the requested quality. A single video download may fall back to
  another MP4. HLS playlists are excluded.
- A partial transfer with a known length and strong ETag can resume once during the call.
  A full response restarts the transfer. A new call starts fresh because an existing file
  may represent another quality. Progress callbacks run inline and can restart from zero.
- The manager writes a temporary file in the destination directory and renames it after
  a complete transfer. An error or cancellation before the rename leaves the previous
  destination intact. Concurrent calls targeting one filename use the last successful
  rename. Replacement uses the temporary file's permissions and does not guarantee
  persistence across power loss.

## Documentation

For detailed documentation, please refer to [Documentation](https://docs.rs/pexels-api).

## License

Licensed under either of

* Apache License, Version 2.0, [LICENSE-APACHE](../LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0
* MIT license [LICENSE-MIT](../LICENSE-MIT) or http://opensource.org/licenses/MIT

at your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as
defined in the Apache-2.0 or MIT license, shall be dual licensed as above, without any additional terms or conditions.
