# Pexels CLI

Pexels CLI is a command-line interface for interacting with the Pexels API. It allows you to search for photos, videos, and collections, as well as retrieve individual media items by their ID.

## Installation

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

Before using the CLI, make sure to set your Pexels API key in a `.env` file:

```sh
PEXELS_API_KEY=your_api_key_here
```

### Commands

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

For detailed documentation, please refer to [Documentation](https://docs.rs/pexels-cli).

## License

Licensed under either of

* Apache License, Version 2.0, [LICENSE-APACHE](../LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0
* MIT license [LICENSE-MIT](../LICENSE-MIT) or http://opensource.org/licenses/MIT

at your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as
defined in the Apache-2.0 or MIT license, shall be dual licensed as above, without any additional terms or conditions.
