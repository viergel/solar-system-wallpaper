mod enums;
mod generate_system;

use enums::PlanetValue;
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{self, Options};
use starfield::planetlib::Body;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io;
use std::path::Path;
use svg::Document;

fn download_file(url: &str, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()?;

    let mut response = client.get(url).send()?;

    if !response.status().is_success() {
        return Err(format!("Failed to download: {}", response.status()).into());
    }

    let mut file = File::create(path)?;

    io::copy(&mut response, &mut file)?;

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bsp_path = Path::new("de421.bsp");

    if !bsp_path.exists() {
        let url = "https://naif.jpl.nasa.gov/pub/naif/generic_kernels/spk/planets/a_old_versions/de421.bsp";
        println!("Downloading BSP file...");
        download_file(url, bsp_path)?;
        println!("BSP file downloaded");
    }

    let star_update_time = 15.0;

    let resolution = [1920.0, 1080.0];
    let offset = [0.0, -20.0];

    let mut planets: HashMap<Body, HashMap<&str, PlanetValue>> = HashMap::new();

    generate_system::parse_planets_static_data(&mut planets);

    let mut static_document = Document::new().set("viewBox", (0, 0, resolution[0], resolution[1]));

    generate_system::generate_background(&mut static_document, resolution);

    let dynamic_document = generate_system::generate_solar_system(
        &mut static_document,
        resolution,
        offset,
        star_update_time,
        &mut planets,
    )?;

    svg::save("./solar_system.svg", &dynamic_document).unwrap();

    let svg_data = fs::read_to_string("./solar_system.svg")?;

    let mut opt = Options::default();
    opt.fontdb_mut().load_system_fonts();

    let tree = usvg::Tree::from_str(&svg_data, &opt)?;

    let mut pixmap =
        Pixmap::new(resolution[0] as u32, resolution[1] as u32).ok_or("Failed to create pixmap")?;

    resvg::render(&tree, Transform::default(), &mut pixmap.as_mut());
    pixmap.save_png("./solar_system.png")?;

    println!("Solar system generated!");

    Ok(())
}
