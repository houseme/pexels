use serde::{Deserialize, Serialize};

/// Represents the response for a list of collections.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CollectionsResponse {
    pub collections: Vec<Collection>,
    pub page: u32,
    pub per_page: u32,
    pub total_results: u32,
    pub next_page: Option<String>,
    pub prev_page: Option<String>,
}

/// Represents a Pexels collection.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Collection {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub private: bool,
    pub media_count: u32,
    pub photos_count: u32,
    pub videos_count: u32,
}

/// Represents the response for a list of media items.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MediaResponse {
    pub id: String,
    pub media: Vec<MediaType>, // An array of media objects. Each object has an extra type attribute to indicate the type of object.
    pub page: u32,
    pub per_page: u32,
    pub total_results: u32,
    pub next_page: Option<String>,
    pub prev_page: Option<String>,
}

/// Enum representing the type of media.
/// Supported values are `photos` and `videos`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "type")]
pub enum MediaType {
    Photo(MediaPhoto),
    Video(MediaVideo),
}

// Manual implementation From<MediaType> to fill type_ field in MediaPhoto and MediaVideo
impl From<MediaType> for MediaPhoto {
    fn from(media: MediaType) -> Self {
        match media {
            MediaType::Photo(photo) => MediaPhoto { type_: "Photo".to_string(), ..photo },
            _ => panic!("Expected Photo"),
        }
    }
}

impl From<MediaType> for MediaVideo {
    fn from(media: MediaType) -> Self {
        match media {
            MediaType::Video(video) => MediaVideo { type_: "Video".to_string(), ..video },
            _ => panic!("Expected Video"),
        }
    }
}

/// Represents a photo media object.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MediaPhoto {
    #[serde(skip)]
    pub type_: String,
    pub id: u32,
    pub width: u32,
    pub height: u32,
    pub url: Option<String>,
    pub photographer: Option<String>,
    pub photographer_url: Option<String>,
    pub photographer_id: u32,
    pub avg_color: String,
    pub src: PhotoSrc,
    pub liked: bool,
    pub alt: String,
}

/// Represents a video media object.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MediaVideo {
    #[serde(skip)]
    pub type_: String,
    pub id: u32,
    pub width: u32,
    pub height: u32,
    pub duration: u32,
    pub full_res: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub url: Option<String>,
    pub image: Option<String>,
    pub avg_color: Option<String>,
    pub user: User,
    pub video_files: Vec<VideoFile>,
    pub video_pictures: Vec<VideoPicture>,
}

/// Represents a Pexels photo.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Photo {
    pub id: u32,
    pub width: u32,
    pub height: u32,
    pub url: String,
    pub photographer: String,
    pub photographer_url: String,
    pub photographer_id: u32,
    pub avg_color: String,
    pub src: PhotoSrc,
    pub liked: bool,
    pub alt: String,
}

/// Represents different image sizes for a photo.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PhotoSrc {
    pub original: String,
    pub large2x: String,
    pub large: String,
    pub medium: String,
    pub small: String,
    pub portrait: String,
    pub landscape: String,
    pub tiny: String,
}

/// Represents the response for a list of photos.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PhotosResponse {
    pub total_results: u32,
    pub page: u32,
    pub per_page: u32,
    pub photos: Vec<Photo>,
    pub next_page: Option<String>,
    pub prev_page: Option<String>,
}

/// Represents the response for a list of videos.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VideoResponse {
    pub page: u32,
    pub per_page: u32,
    pub total_results: u32,
    pub url: String,
    pub videos: Vec<Video>,
    pub prev_page: Option<String>,
    pub next_page: Option<String>,
}

/// Represents a Pexels video.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Video {
    #[serde(default)]
    pub avg_color: Option<String>,
    pub duration: u32,
    #[serde(default)]
    pub full_res: Option<String>,
    pub height: u32,
    pub id: u32,
    #[serde(rename = "image")]
    pub image_url: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(rename = "url")]
    pub video_url: String,
    pub user: User,
    pub video_files: Vec<VideoFile>,
    pub video_pictures: Vec<VideoPicture>,
    pub width: u32,
}

/// Represents a user who created a media item.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct User {
    pub id: u32,
    pub name: String,
    #[serde(rename = "url")]
    pub user_url: String,
}

// Keep the original numeric fields for builder clients. HLS renditions can
// report null dimensions and older responses omit frame rate or size.
fn number_or_zero<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

/// A video file. Zero means unavailable for dimensions, frame rate and byte size.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VideoFile {
    pub file_type: String,
    #[serde(default, deserialize_with = "number_or_zero")]
    pub fps: f64,
    #[serde(default, deserialize_with = "number_or_zero")]
    pub height: u32,
    pub id: u32,
    #[serde(rename = "link")]
    pub file_link: String,
    #[serde(default)]
    pub quality: Option<String>,
    #[serde(default, deserialize_with = "number_or_zero")]
    pub size: u64,
    #[serde(default, deserialize_with = "number_or_zero")]
    pub width: u32,
}

/// Represents a preview picture of a video.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VideoPicture {
    pub id: u32,
    pub nr: u32,
    #[serde(rename = "picture")]
    pub picture_url: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn video_with_stream_and_partial_metadata() {
        let video = json!({
            "id": 42, "width": 1280, "height": 720, "duration": 3,
            "url": "video", "image": "poster",
            "user": {"id": 1, "name": "A", "url": "author"},
            "video_pictures": [],
            "video_files": [
                {"id": 1, "file_type": "video/mp4", "link": "clip.mp4", "quality": "hd",
                 "width": 1280, "height": 720, "fps": 23.976},
                {"id": 2, "file_type": "video/mp4", "link": "stream.m3u8", "quality": "hls",
                 "width": null, "height": null}
            ]
        });
        let typed: crate::models::Video = serde_json::from_value(video.clone()).unwrap();
        assert_eq!(typed.video_files[0].fps, Some(23.976));
        assert_eq!(typed.video_files[1].width, None);
        assert_eq!(typed.video_files[1].size, None);
        let decoded: Video = serde_json::from_value(video.clone()).unwrap();
        assert_eq!(decoded.video_files[0].fps, 23.976);
        assert_eq!(decoded.video_files[1].width, 0);
        assert_eq!(decoded.video_files[1].file_link, "stream.m3u8");
        assert!(decoded.tags.is_empty());

        let mut item = video;
        item["type"] = json!("Video");
        let MediaType::Video(media) = serde_json::from_value(item).unwrap() else {
            panic!("expected a video in the collection");
        };
        assert_eq!(media.video_files.len(), 2);
    }
}
