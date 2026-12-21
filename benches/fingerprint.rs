#[cfg(feature = "hashes")]
use std::{fs::File, io::BufReader, path::PathBuf};

#[cfg(feature = "hashes")]
use criterion::{criterion_group, criterion_main, Criterion};
#[cfg(feature = "hashes")]
use unleash_types::client_features::ClientFeatures;

#[cfg(feature = "hashes")]
fn read_file(path: PathBuf) -> BufReader<File> {
    let f = File::open(path).unwrap();
    BufReader::new(f)
}

#[cfg(feature = "hashes")]
pub fn bench_fingerprint(c: &mut Criterion) {
    let features: ClientFeatures = serde_json::from_reader(read_file(
        "./examples/features_with_variantType.json".into(),
    ))
    .unwrap();
    c.bench_function("fingerprint", |b| {
        b.iter(|| std::hint::black_box(features.fingerprint()))
    });
    c.bench_function("xxh_128", |b| {
        b.iter(|| std::hint::black_box(features.xx3_hash()))
    });
}

#[cfg(feature = "hashes")]
criterion_group!(benches, bench_fingerprint);
#[cfg(feature = "hashes")]
criterion_main!(benches);
