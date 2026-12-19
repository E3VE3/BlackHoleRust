//! Check GPU outputs after capturing the documented set of views.
use macroquad::prelude::Image;
fn read(folder: &str, name: &str) -> Image {
    let bytes = std::fs::read(format!("{folder}/{name}.png")).expect("Missing capture");
    Image::from_file_with_format(&bytes, None).expect("Invalid capture")
}
fn main() {
    let folder = std::env::args().nth(1).expect("Pass the capture directory");
    let base = read(&folder, "inclined");
    let w = base.width as usize;
    let h = base.height as usize;
    // Default window is 1280x800, potentially at Retina scale.
    let scene_w = w * 994 / 1280;
    let mut bright = 0;
    for y in 0..h {
        for x in 0..scene_w {
            let p = (y * w + x) * 4;
            if base.bytes[p] > 150 && base.bytes[p + 1] > 80 {
                bright += 1;
            }
        }
    }
    assert!(bright > scene_w * h / 100, "Scene has no visible disk");
    let center = ((h / 2) * w + scene_w / 2) * 4;
    assert!(
        base.bytes[center..center + 3].iter().all(|v| *v < 30),
        "Central shadow is missing"
    );
    for name in ["face", "edge", "no-lensing", "no-disk", "later"] {
        let other = read(&folder, name);
        assert_eq!((base.width, base.height), (other.width, other.height));
        let mut changed = 0;
        for y in 0..h {
            for x in 0..scene_w {
                let p = (y * w + x) * 4;
                if (0..3).any(|c| base.bytes[p + c].abs_diff(other.bytes[p + c]) > 12) {
                    changed += 1;
                }
            }
        }
        assert!(
            changed > scene_w * h / 200,
            "{name} does not change the scene"
        );
        println!("{name}: {changed} scene pixels changed");
    }
    println!("GPU captures contain a disk, shadow, view changes, lensing, and orbital motion.");
}
