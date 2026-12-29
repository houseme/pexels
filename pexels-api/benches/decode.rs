//! Run with cargo bench -p pexels-api --bench decode. No API calls.
use pexels_api::PhotosResponse;
use serde_json::json;
use std::hint::black_box;
use std::time::Instant;

fn via_value(input: &[u8]) -> PhotosResponse {
    serde_json::from_value(serde_json::from_slice(input).unwrap()).unwrap()
}

fn typed(input: &[u8]) -> PhotosResponse {
    serde_json::from_slice(input).unwrap()
}

fn measure(input: &[u8], decode: fn(&[u8]) -> PhotosResponse) -> u128 {
    const N: u128 = 500;
    let start = Instant::now();
    for _ in 0..N {
        black_box(decode(black_box(input)));
    }
    start.elapsed().as_nanos() / N
}

fn main() {
    if !std::env::args().any(|arg| arg == "--bench") {
        return;
    }
    let photo = json!({
        "id": 1, "width": 1280, "height": 720, "url": "photo", "photographer": "A",
        "photographer_url": "author", "photographer_id": 2, "avg_color": "#ffffff",
        "src": {"original":"original","large2x":"large2x","large":"large","medium":"medium",
                "small":"small","portrait":"portrait","landscape":"landscape","tiny":"tiny"},
        "liked": false, "alt": "Waves at sunrise"
    });
    let input = serde_json::to_vec(&json!({
        "page": 1, "per_page": 80, "total_results": 80, "photos": vec![photo; 80]
    }))
    .unwrap();
    assert_eq!(
        serde_json::to_vec(&via_value(&input)).unwrap(),
        serde_json::to_vec(&typed(&input)).unwrap()
    );
    for _ in 0..25 {
        black_box(via_value(&input));
        black_box(typed(&input));
    }
    println!("{} bytes, 80 photos, ns/page (Value, typed, typed, Value)", input.len());
    for _ in 0..7 {
        println!(
            "{} {} {} {}",
            measure(&input, via_value),
            measure(&input, typed),
            measure(&input, typed),
            measure(&input, via_value)
        );
    }
}
