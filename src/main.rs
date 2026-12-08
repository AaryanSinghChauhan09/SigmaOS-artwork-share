#![forbid(unsafe_code)]
use sigmaos_artwork_share::*;

fn main() {
    println!("artwork roots:");
    for (dir, purpose, imgs, snds) in inventory() {
        println!("  {dir} [{purpose}] images={imgs} sounds={snds}");
    }
    let pkgs = artwork_packages();
    println!("artwork packages: {}", pkgs.len());
    for p in pkgs.iter().take(15) {
        println!("  {p}");
    }
    println!("shareable roots:");
    for s in shareable() {
        println!("  {s}");
    }
}
