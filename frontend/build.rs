use std::path::Path;

fn main() {
    for (cfg, asset) in [
        ("has_ahmadi_logo", "public/brand/ahmadi-logo.png"),
        ("has_equal_housing_logo", "public/brand/equal-housing.png"),
    ] {
        println!("cargo:rustc-check-cfg=cfg({cfg})");
        if Path::new(asset).exists() {
            println!("cargo:rustc-cfg={cfg}");
        }
    }
}
