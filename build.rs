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
    println!("cargo::rerun-if-changed=build.rs");
}
