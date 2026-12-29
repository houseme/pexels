use crate::cli::{Command, Pagination};
use pexels_api::{
    CollectionMediaParams, PaginationParams, PexelsClient, PexelsError, PopularVideoParams,
    SearchParams, VideoSearchParams,
};

impl From<Pagination> for PaginationParams {
    fn from(p: Pagination) -> Self {
        Self::new().page(p.page).per_page(p.per_page)
    }
}

pub async fn run(client: &PexelsClient, command: Command) -> Result<(), PexelsError> {
    match command {
        Command::SearchPhotos { search, color } => {
            let params = SearchParams {
                page: Some(search.pagination.page),
                per_page: Some(search.pagination.per_page),
                orientation: search.orientation,
                size: search.size,
                locale: search.locale.map(|locale| locale.as_str().to_owned()),
                color,
            };
            for photo in client.search_photos(&search.query, &params).await?.photos {
                println!("{photo:?}");
            }
        }
        Command::CuratedPhotos(pagination) => {
            for photo in client.curated_photos(&pagination.into()).await?.photos {
                println!("{photo:?}");
            }
        }
        Command::GetPhoto { id } => println!("{:?}", client.get_photo(id).await?),
        Command::SearchVideos(search) => {
            let params = VideoSearchParams {
                page: Some(search.pagination.page),
                per_page: Some(search.pagination.per_page),
                orientation: search.orientation.map(|o| o.to_string()),
                size: search.size.map(|s| s.to_string()),
                locale: search.locale.map(|locale| locale.as_str().to_owned()),
            };
            for video in client.search_videos(&search.query, &params).await?.videos {
                println!("{video:?}");
            }
        }
        Command::PopularVideos {
            pagination,
            min_width,
            min_height,
            min_duration,
            max_duration,
        } => {
            let params = PopularVideoParams {
                page: Some(pagination.page),
                per_page: Some(pagination.per_page),
                min_width,
                min_height,
                min_duration,
                max_duration,
            };
            for video in client.popular_videos_with_params(&params).await?.videos {
                println!("{video:?}");
            }
        }
        Command::GetVideo { id } => println!("{:?}", client.get_video(id).await?),
        Command::SearchCollections(pagination) => {
            for collection in client.get_collections(&pagination.into()).await?.collections {
                println!("{collection:?}");
            }
        }
        Command::FeaturedCollections(pagination) => {
            for collection in client.get_featured_collections(&pagination.into()).await?.collections
            {
                println!("{collection:?}");
            }
        }
        Command::SearchMedia { id, pagination, media_type, sort } => {
            let params = CollectionMediaParams {
                page: Some(pagination.page),
                per_page: Some(pagination.per_page),
                media_type,
                sort: Some(sort),
            };
            for media in client.get_collection_media_with_params(&id, &params).await?.media {
                println!("{media:?}");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Cli;
    use clap::Parser;
    use std::time::Duration;
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn cli_sends_documented_requests() {
        const PHOTOS: &str = r#"{"photos":[],"page":1,"per_page":15,"total_results":0}"#;
        const VIDEOS: &str = r#"{"videos":[],"page":1,"per_page":15,"total_results":0}"#;
        const COLLECTIONS: &str = r#"{"collections":[],"page":1,"per_page":15,"total_results":0}"#;
        const MEDIA: &str = r#"{"id":"abc","media":[],"page":1,"per_page":15,"total_results":0}"#;
        const PHOTO: &str = r#"{"id":7,"width":100,"height":50,"url":"photo","photographer":"A",
            "liked":true,"src":{"original":"o","large2x":"2x","large":"l","medium":"m",
            "small":"s","portrait":"p","landscape":"ls","tiny":"t"}}"#;
        const VIDEO: &str = r#"{"id":8,"width":100,"height":50,"url":"video","image":"poster",
            "duration":5,"user":{"id":1,"name":"A","url":"author"},"video_pictures":[],
            "video_files":[{"id":4,"quality":"hls","file_type":"video/mp4",
            "width":null,"height":null,"link":"stream.m3u8"}]}"#;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let client = PexelsClient::new("test-key")
            .with_base_url(format!("http://{}/v1/", listener.local_addr().unwrap()));
        for (args, path, response) in [
            ("search-photos -q a&b -p 80 -P 2 --orientation square --size large --color #aabbcc --locale ru-RU",
             "search?query=a%26b&page=2&per_page=80&orientation=square&size=large&color=%23aabbcc&locale=ru-RU", PHOTOS),
            ("curated-photos", "curated?page=1&per_page=15", PHOTOS),
            ("get-photo -i 7", "photos/7", PHOTO),
            ("search-videos -q sky --size small --orientation landscape --locale zh-CN",
             "videos/search?query=sky&page=1&per_page=15&orientation=landscape&size=small&locale=zh-CN", VIDEOS),
            ("popular-videos --min-width 500 --min-height 200 --min-duration 3 --max-duration 8",
             "videos/popular?page=1&per_page=15&min_width=500&min_height=200&min_duration=3&max_duration=8", VIDEOS),
            ("get-video --id 8", "videos/videos/8", VIDEO),
            ("search-collections", "collections?page=1&per_page=15", COLLECTIONS),
            ("featured-collections", "collections/featured?page=1&per_page=15", COLLECTIONS),
            ("search-media --query abc --type photo --sort desc",
             "collections/abc?page=1&per_page=15&type=photos&sort=desc", MEDIA),
            ("collection-media --id abc", "collections/abc?page=1&per_page=15&sort=asc", MEDIA),
        ] {
            let cli = Cli::try_parse_from(std::iter::once("pexels-cli").chain(args.split_whitespace())).unwrap();
            let serve = async {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut lines = BufReader::new(&mut stream).lines();
                assert_eq!(lines.next_line().await.unwrap().unwrap(), format!("GET /v1/{path} HTTP/1.1"));
                let mut authorized = false;
                while let Some(line) = lines.next_line().await.unwrap() {
                    if line.is_empty() {
                        break;
                    }
                    authorized |= line.eq_ignore_ascii_case("authorization: test-key");
                }
                assert!(authorized);
                let reply = format!("HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{response}", response.len());
                stream.write_all(reply.as_bytes()).await.unwrap();
            };
            tokio::time::timeout(Duration::from_secs(5), async {
                tokio::join!(serve, run(&client, cli.command)).1.unwrap();
            }).await.unwrap();
        }
    }
}
