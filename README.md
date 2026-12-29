# Pexels Project

[![Build](https://github.com/houseme/pexels/actions/workflows/build.yml/badge.svg)](https://github.com/houseme/pexels/actions/workflows/build.yml)
[![crates.io](https://img.shields.io/crates/v/pexels-api.svg)](https://crates.io/crates/pexels-api)
[![docs.rs](https://docs.rs/pexels-api/badge.svg)](https://docs.rs/pexels-api/)
[![License](https://img.shields.io/crates/l/pexels-api)](../LICENSE-APACHE)
[![Crates.io](https://img.shields.io/crates/d/pexels-api)](https://crates.io/crates/pexels-api)

This project consists of two main components: `pexels-api` and `pexels-cli`. The `pexels-api` is a Rust library for
interacting with the Pexels API, while the
`pexels-cli` is a command-line interface for using the `pexels-api`.

## Features

- **pexels-api**:
    - Search photos and videos by orientation, size and locale, and filter photos by color
    - Browse curated photos and filter popular videos by dimensions and duration
    - Retrieve individual photos and videos by ID
    - List your collections and filter collection media by type and sort order
    - Retrieve featured collections
    - Supports asynchronous operations

- **pexels-cli**:
    - Access all nine photo, video and collection endpoints from the command line
    - Retrieve individual media items by their ID

## Installation

### pexels-api

Add the following to your `Cargo.toml`:

```toml
[dependencies]
dotenvy = "0.15.7"
pexels-api = { version = "0.1.0" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

### pexels-cli

1. Clone the repository:
    ```sh
    git clone https://github.com/houseme/pexels.git
    ```

2. Navigate to the project directory:
    ```sh
    cd pexels/pexels-cli
    ```

3. Build the project:
    ```sh
    cargo build
    ```

## Usage

Before using the library or CLI, make sure to set your Pexels API key in a `.env` file:

```sh
PEXELS_API_KEY=your_api_key_here
```

### Pexels-api Example

Here is a basic example of how to use the `pexels-api` library:

```rust
use dotenvy::dotenv;
use pexels_api::{
    CollectionMediaParams, MediaSort, MediaType, PaginationParams, PexelsClient,
    PopularVideoParams, SearchParams, VideoSearchParams,
};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();
    let api_key = env::var("PEXELS_API_KEY")?;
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
    let video = client.get_video(3401900).await?;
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

### Pexels-cli Commands

Use `--page` (`-P`, starts at 1) and `--per-page` (`-p`, 1–80, defaults to 15) on list commands.

```sh
cargo run -- search-photos --query "ocean" --orientation landscape --size large --color '#0088ff' --locale en-US
cargo run -- curated-photos --per-page 10 --page 1
cargo run -- get-photo --id 10967

cargo run -- search-videos --query "海洋" --locale zh-CN --orientation portrait --size medium
cargo run -- popular-videos --min-width 1280 --min-height 720 --min-duration 5 --max-duration 60
cargo run -- get-video --id 2499611

cargo run -- search-collections
cargo run -- featured-collections
cargo run -- search-media --id 9mp14cx --type photos --sort desc
```

Use a collection ID from `featured-collections` or `search-collections` (alias `my-collections`).
`search-media` (alias `collection-media`) accepts the old `--query` or `-q` spelling for the ID.
Omit `--type` for mixed results or select `photos` or `videos`. Sort order is `asc` (default) or `desc`.

## Documentation

For detailed documentation, please refer to [pexels-api Documentation](https://docs.rs/pexels-api)
and [pexels-cli Documentation](https://docs.rs/pexels-cli).

## License

Licensed under either of

* Apache License, Version 2.0, [LICENSE-APACHE](./LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0
* MIT license [LICENSE-MIT](./LICENSE-MIT) or http://opensource.org/licenses/MIT

at your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as
defined in the Apache-2.0 or MIT license, shall be dual licensed as above, without any additional terms or conditions.
