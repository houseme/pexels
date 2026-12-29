use super::*;
use crate::models::PhotoSources;
use tempfile::tempdir;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

async fn setup() -> (TcpListener, Photo) {
    let server = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut photo = mock_photo();
    photo.src.original = format!("http://{}/image", server.local_addr().unwrap());
    (server, photo)
}

async fn request(server: &TcpListener) -> (TcpStream, String) {
    let (mut socket, _) = tokio::time::timeout(Duration::from_secs(5), server.accept())
        .await
        .expect("expected a download request")
        .unwrap();
    let mut reader = BufReader::new(&mut socket);
    let mut headers = String::new();
    while reader.read_line(&mut headers).await.unwrap() != 0 {
        if headers.ends_with("\r\n\r\n") {
            break;
        }
    }
    (socket, headers.to_ascii_lowercase())
}

const FULL: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\nConnection: close\r\n\r\nabcdef";

#[tokio::test]
async fn full_response_replaces_instead_of_appending() {
    let (server, photo) = setup().await;
    let dir = tempdir().unwrap();
    let path = dir.path().join("photo_1.jpg");
    fs::write(&path, b"abc").await.unwrap();
    let manager = DownloadManager::new(1);
    let serve = async {
        request(&server).await.0.write_all(FULL).await.unwrap();
    };
    let (_, result) =
        tokio::join!(serve, manager.download_photo(&photo, dir.path(), ImageQuality::Original));
    assert_eq!(result.unwrap(), path);
    assert_eq!(fs::read(path).await.unwrap(), b"abcdef");
}

#[tokio::test]
async fn incomplete_or_unsolicited_partial_response_preserves_previous_file() {
    for reply in [
        &b"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 1-3/4\r\nContent-Length: 3\r\n\r\nbcd"[..],
        b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\nabc",
        b"HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\nContent-Length: 3\r\n\r\nabc",
        b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n",
        b"HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */3\r\nContent-Length: 0\r\n\r\n",
    ] {
        let (server, photo) = setup().await;
        let dir = tempdir().unwrap();
        let path = dir.path().join("photo_1.jpg");
        fs::write(&path, b"old").await.unwrap();
        let manager = DownloadManager::new(1);
        let serve = async { request(&server).await.0.write_all(reply).await.unwrap() };
        let (_, result) = tokio::join!(serve, manager.download_photo(&photo, dir.path(), ImageQuality::Original));
        assert!(result.is_err());
        assert_eq!(fs::read(path).await.unwrap(), b"old");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}

#[tokio::test]
async fn zero_limit_still_makes_progress() {
    let (server, photo) = setup().await;
    let dir = tempdir().unwrap();
    let manager = DownloadManager::new(0);
    tokio::time::timeout(Duration::from_secs(2), async {
        let serve = async { request(&server).await.0.write_all(FULL).await.unwrap() };
        let photos = [photo];
        let batch =
            manager.batch_download_photos(&photos, dir.path(), ImageQuality::Original, None);
        assert_eq!(tokio::join!(serve, batch).1.unwrap().len(), 1);
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn empty_video_returns_error() {
    let video: Video = serde_json::from_str(
        r#"{"id":1,"width":1,"height":1,"duration":1,
        "url":"url","image":"poster","user":{"id":1,"url":"author","name":"A"},
        "video_files":[],"video_pictures":[]}"#,
    )
    .unwrap();
    let dir = tempdir().unwrap();
    let result = DownloadManager::new(1).download_video(&video, dir.path(), VideoQuality::HD).await;
    assert!(matches!(result, Err(PexelsError::DownloadError(_))));
}

fn mock_photo() -> Photo {
    Photo {
        id: 1,
        width: 800,
        height: 600,
        url: "https://www.pexels.com/photo/1".to_string(),
        photographer: "Test Photographer".to_string(),
        photographer_url: Some("https://www.pexels.com/photographer".to_string()),
        photographer_id: Some(1),
        avg_color: Some("#FFFFFF".to_string()),
        src: PhotoSources {
            original: "https://images.pexels.com/photos/1/original.jpg".to_string(),
            large2x: "https://images.pexels.com/photos/1/large2x.jpg".to_string(),
            large: "https://images.pexels.com/photos/1/large.jpg".to_string(),
            medium: "https://images.pexels.com/photos/1/medium.jpg".to_string(),
            small: "https://images.pexels.com/photos/1/small.jpg".to_string(),
            portrait: "https://images.pexels.com/photos/1/portrait.jpg".to_string(),
            landscape: "https://images.pexels.com/photos/1/landscape.jpg".to_string(),
            tiny: "https://images.pexels.com/photos/1/tiny.jpg".to_string(),
        },
        liked: Some(false),
        alt: Some("Test Photo".to_string()),
    }
}

#[tokio::test]
async fn test_get_photo_url() {
    let manager = DownloadManager::new(5);
    let photo = mock_photo();

    assert_eq!(
        manager.get_photo_url(&photo, ImageQuality::Original),
        "https://images.pexels.com/photos/1/original.jpg"
    );
    assert_eq!(
        manager.get_photo_url(&photo, ImageQuality::Large2x),
        "https://images.pexels.com/photos/1/large2x.jpg"
    );
}

#[tokio::test]
async fn resume_requires_a_matching_representation_and_range() {
    let partial = |headers: &str, body: &str| {
        format!("HTTP/1.1 206 Partial Content\r\nConnection: close\r\n{headers}\r\n\r\n{body}")
    };
    let range = "Content-Range: bytes 3-5/6";
    let valid = format!("ETag: \"v1\"\r\n{range}");
    for (reply, expected) in [
        (partial(&valid, "def"), Some("abcdef")),
        ("HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\nnew!".into(), Some("new!")),
        (partial(range, "def"), None),
        (partial(&format!("ETag: \"v2\"\r\n{range}"), "def"), None),
        (partial("ETag: \"v1\"\r\nContent-Range: bytes 2-4/6", "def"), None),
        (partial(&format!("{valid}\r\nContent-Encoding: gzip"), "def"), None),
        (partial(&valid, "defg"), None),
        (partial(&valid, "de"), None),
    ] {
        let (server, photo) = setup().await;
        let dir = tempdir().unwrap();
        let path = dir.path().join("photo_1.jpg");
        fs::write(&path, "old").await.unwrap();
        let manager = DownloadManager::new(1);
        let serve = async {
            let (mut first, headers) = request(&server).await;
            assert!(!headers.contains("range:"));
            first
                .write_all(b"HTTP/1.1 200 OK\r\nETag: \"v1\"\r\nContent-Length: 6\r\n\r\nabc")
                .await
                .unwrap();
            drop(first);
            let (mut second, headers) = request(&server).await;
            assert!(headers.contains("\r\nrange: bytes=3-\r\n"));
            assert!(headers.contains("\r\nif-range: \"v1\"\r\n"));
            second.write_all(reply.as_bytes()).await.unwrap();
        };
        let result = tokio::time::timeout(Duration::from_secs(3), async {
            tokio::join!(serve, manager.download_photo(&photo, dir.path(), ImageQuality::Original))
                .1
        })
        .await
        .unwrap();
        assert_eq!(result.is_ok(), expected.is_some(), "{reply}: {result:?}");
        assert_eq!(fs::read_to_string(path).await.unwrap(), expected.unwrap_or("old"));
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}

#[tokio::test]
async fn batch_is_bounded_deduplicated_and_keeps_input_order() {
    let (server, photo) = setup().await;
    let dir = tempdir().unwrap();
    let photos = [4, 2, 4, 1, 3].map(|id| {
        let mut p = photo.clone();
        p.id = id;
        p.src.original.push_str(&format!("/{id}"));
        p
    });
    let manager = DownloadManager::with_client(Client::builder().no_proxy().build().unwrap(), 2);
    let serve = async {
        let (mut first, a) = request(&server).await;
        let (mut second, b) = request(&server).await;
        assert!(a.contains("/image/4 ") || b.contains("/image/4 "));
        assert!(a.contains("/image/2 ") || b.contains("/image/2 "));
        assert_eq!(manager.permits.available_permits(), 0);
        second.write_all(FULL).await.unwrap();
        let (mut failed, headers) = request(&server).await;
        assert!(headers.contains("/image/1 "));
        // This fixture serves a single request per socket, including errors.
        failed
            .write_all(b"HTTP/1.1 404 Not Found\r\nConnection: close\r\nContent-Length: 0\r\n\r\n")
            .await
            .unwrap();
        let (mut last, headers) = request(&server).await;
        assert!(headers.contains("/image/3 "));
        last.write_all(FULL).await.unwrap();
        first.write_all(FULL).await.unwrap();
    };
    let batch = manager.batch_download_photos(&photos, dir.path(), ImageQuality::Original, None);
    let paths = tokio::time::timeout(Duration::from_secs(5), async {
        tokio::join!(serve, batch).1.unwrap()
    })
    .await
    .unwrap();
    assert_eq!(paths, [4, 2, 3].map(|id| dir.path().join(format!("photo_{id}.jpg"))));
    assert_eq!(manager.permits.available_permits(), 2);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 3);
}

#[tokio::test]
async fn cancelling_a_batch_drops_pending_work_and_keeps_old_file() {
    static STARTED: tokio::sync::Notify = tokio::sync::Notify::const_new();
    let (server, photo) = setup().await;
    let dir = tempdir().unwrap();
    let path = dir.path().join("photo_1.jpg");
    fs::write(&path, b"old").await.unwrap();
    let manager = DownloadManager::new(1);
    let photos = [photo.clone(), Photo { id: 2, ..photo }];
    let mut batch = Box::pin(manager.batch_download_photos(
        &photos,
        dir.path(),
        ImageQuality::Original,
        Some(|_, _| STARTED.notify_one()),
    ));
    let serve = async {
        let (mut socket, _) = request(&server).await;
        socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\nabc").await.unwrap();
        STARTED.notified().await;
        socket
    };
    let socket = tokio::time::timeout(Duration::from_secs(3), async {
        tokio::select! {
            socket = serve => socket,
            result = &mut batch => panic!("unexpected completion: {result:?}"),
        }
    })
    .await
    .unwrap();
    drop(batch);
    drop(socket);
    assert_eq!(manager.permits.available_permits(), 1);
    assert_eq!(fs::read(path).await.unwrap(), b"old");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[tokio::test]
async fn video_batch_skips_hls_and_missing_qualities_and_is_send() {
    let (server, photo) = setup().await;
    let dir = tempdir().unwrap();
    let video: Video = serde_json::from_value(serde_json::json!({
        "id": 2, "width":1280, "height":720, "duration":5, "url":"video", "image":"poster",
        "user":{"id":1, "url":"url","name":"A"}, "video_pictures":[],
        "video_files":[
            {"id":1,"file_type":"video/mp4","quality":"hls","link":"not-an-mp4"},
            {"id":2,"file_type":"video/mp4","quality":"SD","width":640,"height":360,"link":photo.src.original}
        ]
    })).unwrap();
    assert_eq!(video_url(&video, VideoQuality::Tiny, false).unwrap(), photo.src.original);
    assert!(video_url(&video, VideoQuality::HD, false).is_err());
    assert_eq!(video_url(&video, VideoQuality::HD, true).unwrap(), photo.src.original);
    let mut unavailable = video.clone();
    unavailable.id = 3;
    unavailable.video_files.truncate(1);
    let output = dir.path().to_owned();
    let batch = tokio::spawn(async move {
        DownloadManager::new(1)
            .batch_download_videos(&[unavailable, video], output, VideoQuality::SD, None)
            .await
    });
    let serve = async { request(&server).await.0.write_all(FULL).await.unwrap() };
    let paths = tokio::time::timeout(Duration::from_secs(3), async {
        tokio::join!(serve, batch).1.unwrap().unwrap()
    })
    .await
    .unwrap();
    assert_eq!(paths, [dir.path().join("video_2.mp4")]);
    assert_eq!(fs::read(&paths[0]).await.unwrap(), b"abcdef");
}
