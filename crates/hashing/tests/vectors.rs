//! The Rust hash must equal Keroku's Go hash on every vector. Regenerate with vectors/generate.sh.

use std::path::PathBuf;

use ostrakon_hashing::{DHash, Sha256, hash_image};

#[derive(serde::Deserialize)]
struct Vector {
    file: String,
    sha256: String,
    dhash: String,
}

/// Keroku has no flat case: a one colour image gets the bits its float rounding leaves.
const KEROKU_FLAT: &str = "flat.png";

#[test]
fn matches_keroku() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("vectors");
    let vectors: Vec<Vector> = serde_json::from_slice(&std::fs::read(dir.join("vectors.json")).unwrap()).unwrap();
    assert!(vectors.len() >= 19, "vectors.json lost entries");

    let mut wrong = Vec::new();
    for v in &vectors {
        let hashes = hash_image(&std::fs::read(dir.join("images").join(&v.file)).unwrap())
            .unwrap_or_else(|e| panic!("{}: {e}", v.file));
        assert_eq!(hashes.sha256, v.sha256.parse::<Sha256>().unwrap(), "{}", v.file);
        let want: DHash = v.dhash.parse().unwrap();
        match hashes.dhash {
            None => assert_eq!(v.file, KEROKU_FLAT, "only the flat image has no hash"),
            Some(got) if got != want => {
                wrong.push(format!("{}: {got} not {want} ({} bits)", v.file, got.distance(want)));
            }
            Some(_) => {}
        }
    }
    assert!(wrong.is_empty(), "differs from Keroku:\n{}", wrong.join("\n"));
}
