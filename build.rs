#[cfg(any(
    feature = "icons-outlined",
    feature = "icons-filled",
    feature = "icons-twotone",
    feature = "icons-loader"
))]
#[path = "build/icon_pack.rs"]
mod icon_pack;

#[cfg(any(
    feature = "icons-outlined",
    feature = "icons-filled",
    feature = "icons-twotone",
    feature = "icons-loader"
))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    icon_pack::generate()
}

#[cfg(not(any(
    feature = "icons-outlined",
    feature = "icons-filled",
    feature = "icons-twotone",
    feature = "icons-loader"
)))]
fn main() {
    // Cargo activates both Rayon dependencies with the shared feature.
    // Without a bundled family, there is no work for the host pool.
    #[cfg(feature = "parallel")]
    use rayon as _;
    println!("cargo::rerun-if-changed=build.rs");
}
