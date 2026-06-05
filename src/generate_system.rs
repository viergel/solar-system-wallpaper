use crate::enums::PlanetValue;
use chrono::Local;
use core::f64;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use starfield::almanac;
use starfield::jplephem::SpiceKernel;
use starfield::planetlib::{Body, Ephemeris, PlanetError};
use starfield::time::Time;
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use svg::node::element::path::{Data, Parameters};
use svg::node::element::{Circle, RadialGradient, Rectangle, SVG, Stop, Text};
use svg::node::element::{Ellipse, Path};

pub fn generate_solar_system(
    static_document: &mut SVG,
    resolution: [f64; 2],
    offset: [f64; 2],
    star_update_time: f64,
    planets: &mut HashMap<Body, HashMap<&str, PlanetValue>>,
) -> Result<SVG, PlanetError> {
    parse_planets_longitude(planets)?;

    let mut dynamic_document = static_document.clone();

    generate_stars(&mut dynamic_document, resolution, star_update_time);
    generate_asteroids(&mut dynamic_document, resolution, offset);
    generate_sun(&mut dynamic_document, resolution, offset);
    generate_planets(&mut dynamic_document, resolution, offset, planets);

    generate_time(&mut dynamic_document, resolution);

    Ok(dynamic_document)
}

pub fn generate_background(document: &mut SVG, resolution: [f64; 2]) {
    let mut doc = document.clone();

    let background = Rectangle::new()
        .set("x", 0)
        .set("y", 0)
        .set("width", resolution[0] + 1.0)
        .set("height", resolution[1] + 1.0)
        .set("fill", "#0e0e1b");

    doc = doc.add(background);

    *document = doc;
}

fn generate_time(document: &mut SVG, resolution: [f64; 2]) {
    let mut doc = document.clone();

    let now = Local::now();
    let time_str = now.format("%Y-%m-%d %H:%M").to_string();

    let text = Text::new(&time_str)
        .set("x", 20.0)
        .set("y", resolution[1] - 20.0)
        .set("font-family", "Seven Segment")
        .set("font-size", 40)
        .set("fill", "white")
        .set("text-anchor", "left")
        .set("dominant-baseline", "up");

    let text_shadow = Text::new(&time_str)
        .set("x", 20.0 + 2.0)
        .set("y", resolution[1] - 20.0 + 2.0)
        .set("font-family", "Seven Segment")
        .set("font-size", 40)
        .set("fill", "#000000b3")
        .set("text-anchor", "left")
        .set("dominant-baseline", "up");

    doc = doc.add(text_shadow).add(text);

    *document = doc;
}

fn generate_stars(document: &mut SVG, resolution: [f64; 2], star_update_time: f64) {
    let mut doc = document.clone();

    let now = SystemTime::now();
    let secs = now.duration_since(UNIX_EPOCH).unwrap().as_secs_f64();

    let mut seed_rng = StdRng::seed_from_u64(1);
    let mut rand_rng_now = StdRng::seed_from_u64((secs / star_update_time) as u64);
    let mut rand_rng_next = StdRng::seed_from_u64((secs / star_update_time + 1.0) as u64);

    for _ in 0..1000 {
        let x = seed_rng.random_range(0.0..resolution[0]);
        let y = seed_rng.random_range(0.0..resolution[1]);

        let radius_now = rand_rng_now.random_range(0.1..1.0);
        let radius_next = rand_rng_next.random_range(0.1..1.0);

        let radius_kf = (secs % star_update_time) / star_update_time;

        let radius = radius_now * (1.0 - radius_kf) + radius_next * radius_kf;

        let circle = Circle::new()
            .set("cx", x)
            .set("cy", y)
            .set("r", radius)
            .set("fill", "white");

        doc = doc.add(circle);
    }

    *document = doc;
}

fn generate_asteroids(document: &mut SVG, resolution: [f64; 2], offset: [f64; 2]) {
    let mut doc = document.clone();

    let orbit_center = [
        resolution[0] / 2.0 + offset[0],
        resolution[1] / 2.0 - offset[1],
    ];

    let mut seed_rng = StdRng::seed_from_u64(1);

    let now = SystemTime::now();
    let secs = now.duration_since(UNIX_EPOCH).unwrap().as_secs_f64() / 50.0;

    for _ in 0..200 {
        let lon = seed_rng.random_range(0.0..f64::consts::PI * 2.0) + secs.to_radians();
        let dist = 215.0 + seed_rng.random_range(-30.0..30.0);

        let position = [
            orbit_center[0] + lon.cos() * dist,
            orbit_center[1] + lon.sin() * dist,
        ];

        let radius = seed_rng.random_range(0.25..1.0);

        let circle = Circle::new()
            .set("cx", position[0])
            .set("cy", position[1])
            .set("r", radius)
            .set("fill", "white");

        doc = doc.add(circle);
    }

    *document = doc;
}

fn generate_sun(document: &mut SVG, resolution: [f64; 2], offset: [f64; 2]) {
    let mut doc = document.clone();

    let sun_position = [
        resolution[0] / 2.0 + offset[0],
        resolution[1] / 2.0 - offset[1],
    ];

    let sun = Circle::new()
        .set("cx", sun_position[0])
        .set("cy", sun_position[1])
        .set("r", 20)
        .set("fill", "#ffeb3b");

    let gradient = RadialGradient::new()
        .set("id", "radial-pattern-0")
        .set("gradientUnits", "userSpaceOnUse")
        .set("cx", sun_position[0])
        .set("cy", sun_position[1])
        .set("r", 60)
        .set("fx", sun_position[0])
        .set("fy", sun_position[1])
        .set("fr", 0)
        .add(
            Stop::new()
                .set("offset", 0.0)
                .set("stop-color", "rgb(100%, 100%, 60%)")
                .set("stop-opacity", 0.0),
        )
        .add(
            Stop::new()
                .set("offset", 0.2)
                .set("stop-color", "rgb(100%, 100%, 60%)")
                .set("stop-opacity", 0.3),
        )
        .add(
            Stop::new()
                .set("offset", 0.7)
                .set("stop-color", "rgb(0%, 0%, 0%)")
                .set("stop-opacity", 0.0),
        )
        .add(
            Stop::new()
                .set("offset", 1.0)
                .set("stop-color", "rgb(0%, 0%, 0%)")
                .set("stop-opacity", 0.0),
        );

    let gradient_circle = Circle::new()
        .set("cx", sun_position[0])
        .set("cy", sun_position[1])
        .set("r", 60)
        .set("fill", "url(#radial-pattern-0)");

    doc = doc.add(gradient).add(gradient_circle).add(sun);

    *document = doc;
}

fn generate_planets(
    document: &mut SVG,
    resolution: [f64; 2],
    offset: [f64; 2],
    planets: &HashMap<Body, HashMap<&str, PlanetValue>>,
) {
    let mut doc = document.clone();

    let sun_position = [
        resolution[0] / 2.0 + offset[0],
        resolution[1] / 2.0 - offset[1],
    ];

    for body in [
        Body::Mercury,
        Body::Venus,
        Body::Earth,
        Body::Mars,
        Body::Jupiter,
        Body::Saturn,
        Body::Uranus,
        Body::Neptune,
        Body::Moon,
    ] {
        let planet = planets.get(&body).unwrap();

        let PlanetValue::Float(lon) = planet.get("longitude").unwrap() else {
            panic!("error");
        };
        let PlanetValue::Float(dist) = planet.get("distance").unwrap() else {
            panic!("error");
        };
        let PlanetValue::Float(rad) = planet.get("radius").unwrap() else {
            panic!("error");
        };
        let PlanetValue::Str(col) = planet.get("color").unwrap() else {
            panic!("error");
        };

        let orbit_center;

        if body == Body::Moon {
            let earth = planets.get(&Body::Earth).unwrap();

            let PlanetValue::Float(earth_lon) = earth.get("longitude").unwrap() else {
                panic!("error");
            };
            let PlanetValue::Float(earth_dist) = earth.get("distance").unwrap() else {
                panic!("error");
            };

            orbit_center = [
                (resolution[0] / 2.0) + earth_lon.cos() * earth_dist + offset[0],
                (resolution[1] / 2.0) + earth_lon.sin() * earth_dist - offset[1],
            ];
        } else {
            orbit_center = [
                resolution[0] / 2.0 + offset[0],
                resolution[1] / 2.0 - offset[1],
            ];
        }

        let planet_position = [
            orbit_center[0] + lon.cos() * dist,
            orbit_center[1] + lon.sin() * dist,
        ];

        let planet = Circle::new()
            .set("cx", planet_position[0])
            .set("cy", planet_position[1])
            .set("r", rad.to_string())
            .set("fill", col.to_string());

        let orbit = Circle::new()
            .set("cx", orbit_center[0])
            .set("cy", orbit_center[1])
            .set("fill", "none")
            .set("stroke", "#fffafa4d")
            .set("r", dist.to_string());

        let mut planet_sun_atan = ((planet_position[1] - sun_position[1])
            / (planet_position[0] - sun_position[0]))
            .atan();

        if planet_position[0] - sun_position[0] < 0.0 {
            planet_sun_atan += std::f64::consts::PI;
        }

        let shadow_data_1 = Data::new()
            .move_to((planet_position[0] - rad, planet_position[1]))
            .elliptical_arc_to(Parameters::from((
                (*rad as f32) * 1.0,
                (*rad as f32) * 1.0,
                0.0,
                0.0,
                0.0,
                (planet_position[0] + rad) as f32,
                planet_position[1] as f32,
            )))
            .close();
        let shadow_1 = Path::new()
            .set("d", shadow_data_1)
            .set("fill", "#00000080")
            .set(
                "transform",
                format!(
                    "rotate({} {} {})",
                    planet_sun_atan.to_degrees() - 90.0,
                    planet_position[0],
                    planet_position[1]
                ),
            );

        let shadow_2 = Ellipse::new()
            .set("cx", planet_position[0])
            .set("cy", planet_position[1])
            .set("rx", rad.to_string())
            .set("ry", (rad * 0.3).to_string())
            .set("fill", col.to_string())
            .set(
                "transform",
                format!(
                    "rotate({} {} {})",
                    planet_sun_atan.to_degrees() - 90.0,
                    planet_position[0],
                    planet_position[1]
                ),
            );
        if body == Body::Saturn {
            let rings_1_size = [1.8, 0.45];

            let ring_1_back_data = Data::new()
                .move_to((planet_position[0] - rad, planet_position[1]))
                .elliptical_arc_to(Parameters::from((
                    (*rad as f32) * 1.0,
                    (*rad as f32) * 1.0,
                    0.0,
                    0.0,
                    1.0,
                    (planet_position[0] + rad) as f32,
                    planet_position[1] as f32,
                )));
            let ring_1_back = Path::new()
                .set("d", ring_1_back_data)
                .set("stroke", "#d4b038")
                .set("stroke-width", "3.5")
                .set("fill", "#00000000")
                .set(
                    "transform",
                    format!(
                        "rotate({} {} {}) translate({} {}) scale({} {}) translate({} {})",
                        planet_sun_atan.to_degrees() - 25.0,
                        planet_position[0],
                        planet_position[1],
                        planet_position[0],
                        planet_position[1],
                        rings_1_size[0],
                        rings_1_size[1],
                        -(planet_position[0]),
                        -(planet_position[1]),
                    ),
                );

            let ring_1_front_data = Data::new()
                .move_to((planet_position[0] - rad, planet_position[1]))
                .elliptical_arc_to(Parameters::from((
                    (*rad as f32) * 1.0,
                    (*rad as f32) * 1.0,
                    0.0,
                    0.0,
                    0.0,
                    (planet_position[0] + rad) as f32,
                    planet_position[1] as f32,
                )));
            let ring_1_front = Path::new()
                .set("d", ring_1_front_data)
                .set("stroke", "#d4b038")
                .set("stroke-width", "3.5")
                .set("fill", "#00000000")
                .set(
                    "transform",
                    format!(
                        "rotate({} {} {}) translate({} {}) scale({} {}) translate({} {})",
                        planet_sun_atan.to_degrees() - 25.0,
                        planet_position[0],
                        planet_position[1],
                        planet_position[0],
                        planet_position[1],
                        rings_1_size[0],
                        rings_1_size[1],
                        -(planet_position[0]),
                        -(planet_position[1]),
                    ),
                );

            let rings_2_size = [1.35, 0.35];

            let ring_2_back_data = Data::new()
                .move_to((planet_position[0] - rad, planet_position[1]))
                .elliptical_arc_to(Parameters::from((
                    (*rad as f32) * 1.0,
                    (*rad as f32) * 1.0,
                    0.0,
                    0.0,
                    1.0,
                    (planet_position[0] + rad) as f32,
                    planet_position[1] as f32,
                )));
            let ring_2_back = Path::new()
                .set("d", ring_2_back_data)
                .set("stroke", "#b8870a")
                .set("stroke-width", "3")
                .set("fill", "#00000000")
                .set(
                    "transform",
                    format!(
                        "rotate({} {} {}) translate({} {}) scale({} {}) translate({} {})",
                        planet_sun_atan.to_degrees() - 25.0,
                        planet_position[0],
                        planet_position[1],
                        planet_position[0],
                        planet_position[1],
                        rings_2_size[0],
                        rings_2_size[1],
                        -(planet_position[0]),
                        -(planet_position[1]),
                    ),
                );

            let ring_2_front_data = Data::new()
                .move_to((planet_position[0] - rad, planet_position[1]))
                .elliptical_arc_to(Parameters::from((
                    (*rad as f32) * 1.0,
                    (*rad as f32) * 1.0,
                    0.0,
                    0.0,
                    0.0,
                    (planet_position[0] + rad) as f32,
                    planet_position[1] as f32,
                )));
            let ring_2_front = Path::new()
                .set("d", ring_2_front_data)
                .set("stroke", "#b8870a")
                .set("stroke-width", "3")
                .set("fill", "#00000000")
                .set(
                    "transform",
                    format!(
                        "rotate({} {} {}) translate({} {}) scale({} {}) translate({} {})",
                        planet_sun_atan.to_degrees() - 25.0,
                        planet_position[0],
                        planet_position[1],
                        planet_position[0],
                        planet_position[1],
                        rings_2_size[0],
                        rings_2_size[1],
                        -(planet_position[0]),
                        -(planet_position[1]),
                    ),
                );

            doc = doc
                .add(orbit)
                .add(ring_1_back)
                .add(ring_2_back)
                .add(planet)
                .add(shadow_1)
                .add(shadow_2)
                .add(ring_1_front)
                .add(ring_2_front);
        } else {
            doc = doc.add(orbit).add(planet).add(shadow_1).add(shadow_2);
        }
    }

    *document = doc;
}

pub fn parse_planets_static_data(planets: &mut HashMap<Body, HashMap<&str, PlanetValue>>) {
    for body in [
        Body::Mercury,
        Body::Venus,
        Body::Earth,
        Body::Mars,
        Body::Jupiter,
        Body::Saturn,
        Body::Uranus,
        Body::Neptune,
        Body::Moon,
    ] {
        planets.insert(body, HashMap::new());

        let planet = planets.get_mut(&body).unwrap();

        let mut distance = 0.0;
        let mut radius = 0.0;
        let mut color = String::new();

        if body == Body::Mercury {
            distance = 40.0;
            radius = 3.0;
            color = String::from("#c0c0c0");
        } else if body == Body::Venus {
            distance = 80.0;
            radius = 8.0;
            color = String::from("#ffc649");
        } else if body == Body::Earth {
            distance = 120.0;
            radius = 9.0;
            color = String::from("#6b93d6");
        } else if body == Body::Mars {
            distance = 170.0;
            radius = 5.0;
            color = String::from("#cd5c5c");
        } else if body == Body::Jupiter {
            distance = 260.0;
            radius = 32.0;
            color = String::from("#d2b48c");
        } else if body == Body::Saturn {
            distance = 340.0;
            radius = 28.0;
            color = String::from("#fadb8a");
        } else if body == Body::Uranus {
            distance = 420.0;
            radius = 20.0;
            color = String::from("#4fd0e7");
        } else if body == Body::Neptune {
            distance = 480.0;
            radius = 19.0;
            color = String::from("#4b70dd");
        } else if body == Body::Moon {
            distance = 20.0;
            radius = 2.0;
            color = String::from("#c0c0c0");
        }

        planet.insert("distance", PlanetValue::Float(distance));
        planet.insert("radius", PlanetValue::Float(radius));
        planet.insert("color", PlanetValue::Str(color));
    }
}

fn parse_planets_longitude(
    planets: &mut HashMap<Body, HashMap<&str, PlanetValue>>,
) -> Result<(), PlanetError> {
    let kernel = SpiceKernel::open("de421.bsp")?;
    let mut eph = Ephemeris::from_kernel(kernel);
    let time = Time::now();

    for body in [
        Body::Mercury,
        Body::Venus,
        Body::Earth,
        Body::Mars,
        Body::Jupiter,
        Body::Saturn,
        Body::Uranus,
        Body::Neptune,
    ] {
        let planet = planets.get_mut(&body).unwrap();

        let ecliptic = eph.ecliptic_state(body, &time)?;
        planet.insert("longitude", PlanetValue::Float(ecliptic.longitude()));
    }

    // moon
    let planet = planets.get_mut(&Body::Moon).unwrap();
    let mut kernel_for_moon = SpiceKernel::open("de421.bsp")?;
    let lon_rad = almanac::moon_ecliptic_longitude(&mut kernel_for_moon, &[time.tdb()]);
    planet.insert("longitude", PlanetValue::Float(lon_rad[0]));

    Ok(())
}
