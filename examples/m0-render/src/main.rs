#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    gaf_m0_render::run()
}

#[cfg(target_arch = "wasm32")]
fn main() {}
