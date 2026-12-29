# Changelog

## [Unreleased]

### Added

- Exported `ImageQuality` and `VideoQuality` for `DownloadManager`.
- Added a reproducible photo-page decode benchmark (`cargo bench -p pexels-api --bench decode`).

- Exposed typed client responses and optional video file metadata, photo likes and video page URLs.
- Added CLI commands for curated photos, popular videos and featured collections, plus search filters and collection IDs.

- Added documented `PexelsClient` support for featured collections, popular video filters, and collection media `type`/`sort` filters.

### Fixed

- Fixed conflicting pagination flags, Russian locale encoding and orientation errors.
- Handled HLS and missing video metadata in builder responses and reported HTTP errors before decoding.

### Changed

- Reuse parsed base URLs and encode filters directly in requests. Cloned clients share the HTTP pool.
- Validate search terms and pagination in `PexelsClient`. Both clients limit JSON responses to 16 MiB.
  Malformed JSON now returns `JsonParseError` from `PexelsClient` as well.
- Start a single-threaded CLI runtime after argument parsing. Buffer output and exit cleanly when a pipe closes.

- Decode builder responses directly into their Rust types with a 30-second request timeout.
- Bound concurrent transfers across batches, deduplicate IDs and publish completed files by rename.
- Resume interrupted transfers only within a call using a strong ETag and a verified byte range.
  Pre-existing files are no longer treated as partial downloads.

- Split CI tests into default offline-safe tests and optional live Pexels API tests that run only when `PEXELS_API_KEY` is configured.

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
