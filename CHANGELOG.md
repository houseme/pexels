# Changelog

## [Unreleased]

## [0.2.0] - 2026-12-30

### Highlights

- Use all nine Pexels endpoints from the CLI, including curated photos, popular videos and featured collections.
- Filter searches by orientation, size, color or locale. Filter popular videos by resolution and duration, and collection media by type and sort order.
- Match typed photo and video responses, including mixed collections and optional HLS metadata.
- Share the HTTP pool across client clones, encode filters directly, and decode builder responses without an intermediate JSON tree.
- Bound concurrent downloads, deduplicate batch IDs and replace destinations only after successful transfers.

### Compatibility

- Use `-p` for items per page and `-P` for the page number. Existing long options and `search-media --query` still work.
- `PexelsClient` rejects blank queries and invalid pagination. Both clients limit JSON metadata to 16 MiB. Malformed JSON returns `JsonParseError`.
- Builder requests time out after 30 seconds. A download can resume once within a call using a strong ETag and a verified byte range. Existing files are never assumed to be partial.
- Fixed Russian locale encoding, orientation errors, incomplete video metadata and handling of closed output pipes.

### Distribution

- Publish both crates with crates.io Trusted Publishing and create GitHub release notes only after both packages are available.

## [0.1.0] - 2026-07-16

### Changed

- Updated `workflows` Config file

### Add

- Add `Roadmap.md` for project planning and feature tracking.

## [0.0.4] - 2025-01-08

### Changed

- Optimized the structure of `search_media`.
- Improved test code.

### Removed

- Removed invalid `println` statements.

## [0.0.3] - 2025-01-03

### Changed

- Replaced `dotenv` crate with `dotenvy` for environment variable management.
- Optimized `Cargo.toml` for `pexels-cli`.
- Added comments to `main.rs` in `pexels-cli`.
- Updated comments and example code in `lib.rs`.
- Improved content in `README.md`.

### Fixed

- Improved error handling in `MediaType` example to prevent panics.

## [0.0.2] - 2025-01-01

### Added

- Initial implementation of `pexels-api` library for interacting with the Pexels API.
- Initial implementation of `pexels-cli` command-line interface for using the `pexels-api`.
- Comprehensive `README.md` for both `pexels-api` and `pexels-cli`.
- Example usage in `README.md` for `pexels-api`.
- Detailed documentation for `pexels-cli` commands in `README.md`.

### Changed

- Optimized `Cargo.toml` for `pexels-cli`.
- Added comments to `main.rs` in `pexels-cli`.

### Fixed

- N/A

## [0.0.1] - 2024-12-31

- Initial release.
