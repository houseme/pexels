use clap::{Args, Parser, Subcommand};
use pexels_api::{Hex, Locale, MediaSort, MediaType, Orientation, Size};

#[derive(Parser, Debug)]
#[command(name = "pexels-cli", version, about = "A CLI for interacting with the Pexels API")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Args, Debug)]
pub struct Pagination {
    /// Results per page (1-80)
    #[arg(short = 'p', long, default_value_t = 15, value_parser = clap::value_parser!(u32).range(1..=80))]
    pub per_page: u32,
    #[arg(short = 'P', long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..))]
    pub page: u32,
}

#[derive(Args, Debug)]
pub struct Search {
    #[arg(short, long, value_parser = non_blank)]
    pub query: String,
    /// landscape, portrait or square
    #[arg(long)]
    pub orientation: Option<Orientation>,
    /// large, medium or small
    #[arg(long)]
    pub size: Option<Size>,
    /// Search locale, e.g. en-US or zh-CN
    #[arg(long)]
    pub locale: Option<Locale>,
    #[command(flatten)]
    pub pagination: Pagination,
}

fn non_blank(value: &str) -> Result<String, &'static str> {
    if value.trim().is_empty() {
        return Err("expected a non-empty value");
    }
    Ok(value.to_owned())
}

fn color(value: &str) -> Result<String, &'static str> {
    let name = value.to_ascii_lowercase();
    match name.as_str() {
        "red" | "orange" | "yellow" | "green" | "turquoise" | "blue" | "violet" | "pink"
        | "brown" | "black" | "gray" | "white" => Ok(name),
        _ if Hex::from_borrowed_str(value).is_ok() => Ok(value.to_owned()),
        _ => Err("expected a Pexels color name or #RRGGBB"),
    }
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Search for photos
    SearchPhotos {
        #[command(flatten)]
        search: Search,
        /// Color name or quoted hex code, e.g. '#00aaff'
        #[arg(long, value_parser = color)]
        color: Option<String>,
    },
    /// Browse photos curated by Pexels
    CuratedPhotos(Pagination),
    /// Search for videos
    SearchVideos(Search),
    /// Browse popular videos by dimensions (pixels) and duration (seconds)
    PopularVideos {
        #[command(flatten)]
        pagination: Pagination,
        #[arg(long)]
        min_width: Option<u32>,
        #[arg(long)]
        min_height: Option<u32>,
        #[arg(long)]
        min_duration: Option<u32>,
        #[arg(long)]
        max_duration: Option<u32>,
    },
    /// Get a specific photo by ID
    GetPhoto {
        #[arg(short, long, value_parser = clap::value_parser!(u64).range(1..))]
        id: u64,
    },
    /// Get a specific video by ID
    GetVideo {
        #[arg(short, long, value_parser = clap::value_parser!(u64).range(1..))]
        id: u64,
    },
    /// List the authenticated user's collections
    #[command(visible_alias = "my-collections")]
    SearchCollections(Pagination),
    /// List collections featured by Pexels
    FeaturedCollections(Pagination),
    /// Get photos and videos in a collection by its ID
    #[command(visible_alias = "collection-media")]
    SearchMedia {
        #[arg(short, long, visible_alias = "query", visible_short_alias = 'q', value_parser = non_blank)]
        id: String,
        #[command(flatten)]
        pagination: Pagination,
        /// photos or videos (defaults to both)
        #[arg(short = 't', long = "type")]
        media_type: Option<MediaType>,
        /// asc or desc
        #[arg(short, long, default_value = "asc")]
        sort: MediaSort,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn every_command_has_unique_options_and_working_help() {
        let cli = Cli::command();
        cli.clone().debug_assert();
        assert_eq!(cli.get_subcommands().count(), 9);
        for sub in cli.get_subcommands() {
            let error = Cli::try_parse_from(["pexels-cli", sub.get_name(), "--help"]).unwrap_err();
            assert_eq!(error.kind(), clap::error::ErrorKind::DisplayHelp);
        }
    }

    #[test]
    fn rejects_invalid_filters_and_pagination() {
        for args in [
            "curated-photos --per-page 81",
            "search-collections --page 0",
            "featured-collections --per-page 0",
            "search-videos -q cat --locale xx",
            "search-photos -q cat --size giant",
            "search-photos -q cat --orientation diagonal",
            "search-photos -q cat --color #123",
            "search-media -q collection --sort latest",
            "search-media --id collection --type text",
        ] {
            let err =
                Cli::try_parse_from(std::iter::once("pexels-cli").chain(args.split_whitespace()))
                    .unwrap_err();
            assert_eq!(err.kind(), clap::error::ErrorKind::ValueValidation, "{args}");
        }
    }
}
