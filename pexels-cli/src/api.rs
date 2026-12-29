use std::fmt::Debug;
use std::io::{self, BufWriter, Write};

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

fn print_items<T: Debug>(
    output: impl Write,
    items: impl IntoIterator<Item = T>,
) -> Result<(), PexelsError> {
    let mut writer = BufWriter::new(output);
    let result = items
        .into_iter()
        .try_for_each(|item| writeln!(writer, "{item:?}"))
        .and_then(|()| writer.flush());
    match result {
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        other => other.map_err(PexelsError::from),
    }
}

pub async fn run(
    client: &PexelsClient,
    command: Command,
    output: impl Write,
) -> Result<(), PexelsError> {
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
            print_items(output, client.search_photos(&search.query, &params).await?.photos)
        }
        Command::CuratedPhotos(pagination) => {
            print_items(output, client.curated_photos(&pagination.into()).await?.photos)
        }
        Command::GetPhoto { id } => print_items(output, [client.get_photo(id).await?]),
        Command::SearchVideos(search) => {
            let params = VideoSearchParams {
                page: Some(search.pagination.page),
                per_page: Some(search.pagination.per_page),
                orientation: search.orientation.map(|o| o.to_string()),
                size: search.size.map(|s| s.to_string()),
                locale: search.locale.map(|locale| locale.as_str().to_owned()),
            };
            print_items(output, client.search_videos(&search.query, &params).await?.videos)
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
            print_items(output, client.popular_videos_with_params(&params).await?.videos)
        }
        Command::GetVideo { id } => print_items(output, [client.get_video(id).await?]),
        Command::SearchCollections(pagination) => {
            print_items(output, client.get_collections(&pagination.into()).await?.collections)
        }
        Command::FeaturedCollections(pagination) => print_items(
            output,
            client.get_featured_collections(&pagination.into()).await?.collections,
        ),
        Command::SearchMedia { id, pagination, media_type, sort } => {
            let params = CollectionMediaParams {
                page: Some(pagination.page),
                per_page: Some(pagination.per_page),
                media_type,
                sort: Some(sort),
            };
            print_items(output, client.get_collection_media_with_params(&id, &params).await?.media)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Cli;
    use clap::Parser;
    use std::time::Duration;
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::TcpListener;

    #[test]
    fn output_preserves_lines_and_only_ignores_broken_pipes() {
        let mut out = Vec::new();
        print_items(&mut out, [1, 2, 3]).unwrap();
        assert_eq!(out, b"1\n2\n3\n");

        struct FailingWriter(io::ErrorKind);
        impl Write for FailingWriter {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(self.0.into())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        print_items(FailingWriter(io::ErrorKind::BrokenPipe), [1]).unwrap();
        assert!(matches!(
            print_items(FailingWriter(io::ErrorKind::PermissionDenied), [1]),
            Err(PexelsError::IoError(error)) if error.kind() == io::ErrorKind::PermissionDenied
        ));
    }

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
                let mut output = Vec::new();
                tokio::join!(serve, run(&client, cli.command, &mut output)).1.unwrap();
                match response {
                    PHOTO => assert!(output.starts_with(b"Photo { id: 7,")),
                    VIDEO => assert!(output.starts_with(b"Video { id: 8,")),
                    _ => assert!(output.is_empty()),
                }
            }).await.unwrap();
        }
    }
}
