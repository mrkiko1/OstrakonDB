use std::io::Cursor;

use image::{DynamicImage, ImageFormat, RgbImage, Rgba, RgbaImage};
use ostrakon_hashing::{ImageError, MAX_BYTES, NEAR_BITS, decode, hash_image};

fn encode(image: &DynamicImage, format: ImageFormat) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    image.write_to(&mut out, format).unwrap();
    out.into_inner()
}

fn picture(w: u32, h: u32) -> DynamicImage {
    let byte = |v: u32| u8::try_from(v % 256).unwrap();
    DynamicImage::ImageRgb8(RgbImage::from_fn(w, h, |x, y| [byte(x * 7), byte(y * 13), byte(x ^ y)].into()))
}

/// A PNG that claims a huge canvas and holds no pixels: a decompression bomb's header.
fn png_claiming(w: u32, h: u32) -> Vec<u8> {
    let real = encode(&picture(1, 1), ImageFormat::Png);
    let mut png = real.clone();
    png[16..20].copy_from_slice(&w.to_be_bytes());
    png[20..24].copy_from_slice(&h.to_be_bytes());
    let crc = crc32(&png[12..29]);
    png[29..33].copy_from_slice(&crc.to_be_bytes());
    png
}

fn crc32(data: &[u8]) -> u32 {
    !data.iter().fold(!0u32, |crc, &b| {
        (0..8).fold(crc ^ u32::from(b), |c, _| (c >> 1) ^ (0xedb8_8320 & (c & 1).wrapping_neg()))
    })
}

#[test]
fn refuses_what_it_should() {
    let cases: [(&str, Vec<u8>, ImageError); 6] = [
        ("empty", Vec::new(), ImageError::Unsupported),
        ("text", b"not an image at all".to_vec(), ImageError::Unsupported),
        ("bmp", encode(&picture(40, 40), ImageFormat::Bmp), ImageError::Unsupported),
        ("bomb", png_claiming(60_000, 60_000), ImageError::TooManyPixels),
        ("truncated", encode(&picture(200, 200), ImageFormat::Png)[..300].to_vec(), ImageError::Damaged),
        ("too big", vec![0; MAX_BYTES + 1], ImageError::TooLarge),
    ];
    for (name, bytes, want) in cases {
        assert_eq!(decode(&bytes).err(), Some(want), "{name}");
    }
}

#[test]
fn just_under_the_pixel_limit_is_read_from_the_header() {
    // 6000 x 4000 is exactly 24 megapixels: allowed by size, then refused only because it is empty
    assert_eq!(decode(&png_claiming(6000, 4000)).err(), Some(ImageError::Damaged));
    assert_eq!(decode(&png_claiming(6000, 4001)).err(), Some(ImageError::TooManyPixels));
}

fn vector_image(name: &str) -> Vec<u8> {
    std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("vectors/images").join(name)).unwrap()
}

#[test]
fn near_copies_stay_close_and_others_do_not() {
    let original = vector_image("photo.png");
    let a = hash_image(&original).unwrap().dhash.unwrap();
    let smaller = decode(&original).unwrap().resize_exact(150, 100, image::imageops::FilterType::Triangle);
    let b = hash_image(&encode(&smaller, ImageFormat::Jpeg)).unwrap().dhash.unwrap();
    assert!(a.is_near(b, NEAR_BITS), "resized and recompressed copy is {} bits away", a.distance(b));

    let c = hash_image(&vector_image("odd-size.png")).unwrap().dhash.unwrap();
    assert!(a.distance(c) >= 10, "a different image is only {} bits away", a.distance(c));
}

#[test]
fn exact_hash_is_of_the_file_not_the_pixels() {
    let image = picture(64, 64);
    let png = hash_image(&encode(&image, ImageFormat::Png)).unwrap();
    let gif = hash_image(&encode(&image, ImageFormat::Gif)).unwrap();
    assert_ne!(png.sha256, gif.sha256);
}

/// Editors keep whatever colour sits under a clear pixel. Alpha is applied before luminance, over
/// black as Keroku does, so two files that look the same hash the same.
#[test]
fn colour_hidden_under_clear_pixels_changes_nothing() {
    let png = |hidden: [u8; 3]| {
        let image = RgbaImage::from_fn(90, 80, |x, y| {
            let shade = u8::try_from((x * 7 + y * 3) % 256).unwrap();
            if (x + y) % 3 == 0 { Rgba([hidden[0], hidden[1], hidden[2], 0]) } else { Rgba([shade, shade, shade, 200]) }
        });
        encode(&DynamicImage::ImageRgba8(image), ImageFormat::Png)
    };
    let black = hash_image(&png([0, 0, 0])).unwrap();
    let loud = hash_image(&png([255, 0, 200])).unwrap();
    assert_ne!(black.sha256, loud.sha256);
    assert_eq!(black.dhash, loud.dhash);
}
