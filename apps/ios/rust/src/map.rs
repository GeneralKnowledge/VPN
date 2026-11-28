//! Map pins that never sit on top of each other: places are projected onto
//! the screen as Apple's Web Mercator map draws them, and any that would
//! land within `PIN_SEPARATION_POINTS` of an earlier pin join it.
//!
//! Brought over from Soundscape's Radio Map in ixOS (`live_map_pins`),
//! made generic over ids. It moves into the Forge framework once both apps
//! have passed on the phone (ixOS: extract on a second use, after both are
//! proven).

/// What part of the map is on screen once it stops moving: the centre, how
/// many degrees of longitude the view spans, and its size in points.
#[derive(uniffi::Record, Clone, Copy, Debug, PartialEq)]
pub struct PinArea {
    pub center_latitude: f64,
    pub center_longitude: f64,
    pub longitude_delta: f64,
    pub width: f64,
    pub height: f64,
}

/// Something to pin: its id and where it is (degrees, WGS 84).
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct PinPlace {
    pub id: String,
    pub latitude: f64,
    pub longitude: f64,
}

/// One pin: drawn where its first point is, holding the ids of every point
/// grouped into it, in the order given.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct PinGroup {
    pub latitude: f64,
    pub longitude: f64,
    pub ids: Vec<String>,
}

/// How far apart, in points, two pins' centres must be to be drawn apart.
/// Pins are at most 34 points across, so pins this far apart never overlap.
pub const PIN_SEPARATION_POINTS: f64 = 40.0;

/// Web Mercator latitudes stop here (as Apple's and every web map's do).
const MERCATOR_LIMIT: f64 = 85.051_128_78;

fn mercator_y(latitude: f64) -> f64 {
    let phi = latitude.clamp(-MERCATOR_LIMIT, MERCATOR_LIMIT).to_radians();
    (std::f64::consts::FRAC_PI_4 + phi / 2.0).tan().ln()
}

fn usable(latitude: f64, longitude: f64) -> bool {
    latitude.is_finite()
        && longitude.is_finite()
        && (-90.0..=90.0).contains(&latitude)
        && (-180.0..=180.0).contains(&longitude)
}

/// Where (`latitude`, `longitude`) falls on screen, in points from the
/// view's centre (x east, y south). Longitude wraps the short way round.
pub fn screen_point(view: &PinArea, latitude: f64, longitude: f64) -> (f64, f64) {
    let delta = if view.longitude_delta.is_finite() && view.longitude_delta > 0.0 {
        view.longitude_delta.min(360.0)
    } else {
        360.0
    };
    // Points per radian, the same both ways: Mercator keeps shapes.
    let scale = view.width.max(1.0) / delta.to_radians();
    let across = (longitude - view.center_longitude + 180.0).rem_euclid(360.0) - 180.0;
    let x = across.to_radians() * scale;
    let y = (mercator_y(view.center_latitude) - mercator_y(latitude)) * scale;
    (x, y)
}

/// Groups `places` (most important first, those on screen ahead of those
/// off it) into pins for the map in `area`: each joins the first pin less than `PIN_SEPARATION_POINTS` from it on
/// screen, or becomes a pin of its own. Points with impossible coordinates
/// are left out. On a rotated, tilted or 3D globe view the flat projection
/// is an approximation.
#[uniffi::export]
pub fn group_pins(area: PinArea, places: Vec<PinPlace>) -> Vec<PinGroup> {
    // Places on screen go first (keeping their order), so one off screen
    // never anchors, and so hides, the pin of one on screen.
    let (half_w, half_h) = (area.width.max(1.0) / 2.0, area.height.max(1.0) / 2.0);
    let mut placed: Vec<((f64, f64), PinPlace)> = places
        .into_iter()
        .filter(|p| usable(p.latitude, p.longitude))
        .map(|p| (screen_point(&area, p.latitude, p.longitude), p))
        .collect();
    placed.sort_by_key(|((x, y), _)| x.abs() > half_w || y.abs() > half_h);
    let mut pins: Vec<((f64, f64), PinGroup)> = Vec::new();
    for ((x, y), point) in placed {
        match pins
            .iter_mut()
            .find(|((px, py), _)| (px - x).hypot(py - y) < PIN_SEPARATION_POINTS)
        {
            Some((_, pin)) => pin.ids.push(point.id),
            None => pins.push((
                (x, y),
                PinGroup {
                    latitude: point.latitude,
                    longitude: point.longitude,
                    ids: vec![point.id],
                },
            )),
        }
    }
    pins.into_iter().map(|(_, pin)| pin).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(places: &[(f64, f64)]) -> Vec<PinPlace> {
        places
            .iter()
            .enumerate()
            .map(|(i, &(latitude, longitude))| PinPlace {
                id: format!("p{i}"),
                latitude,
                longitude,
            })
            .collect()
    }

    fn view(centre: (f64, f64), longitude_delta: f64) -> PinArea {
        PinArea {
            center_latitude: centre.0,
            center_longitude: centre.1,
            longitude_delta,
            width: 400.0,
            height: 800.0,
        }
    }

    fn sizes(pins: &[PinGroup]) -> Vec<usize> {
        pins.iter().map(|p| p.ids.len()).collect()
    }

    #[test]
    fn overlapping_pins_share_one_whichever_side_of_a_line_they_fall() {
        let pins = group_pins(
            view((1.0, 0.1), 1.0),
            points(&[(0.999_999, 0.1), (1.000_001, 0.1)]),
        );
        assert_eq!(sizes(&pins), vec![2]);
        assert_eq!(pins[0].ids[0], "p0");
        assert_eq!(pins[0].latitude, 0.999_999);
    }

    #[test]
    fn grouping_follows_the_zoom() {
        // London and Amsterdam: about 4.9 degrees of longitude apart.
        let cities = || points(&[(51.51, -0.13), (52.37, 4.9)]);
        assert_eq!(
            sizes(&group_pins(view((52.0, 2.0), 20.0), cities())),
            vec![1, 1]
        );
        assert_eq!(
            sizes(&group_pins(view((52.0, 2.0), 200.0), cities())),
            vec![2]
        );
    }

    #[test]
    fn near_the_poles_latitude_stretches_as_the_map_draws_it() {
        let at = |lat: f64| points(&[(lat, 5.0), (lat + 0.09, 5.0)]);
        assert_eq!(sizes(&group_pins(view((0.0, 5.0), 1.0), at(0.0))), vec![2]);
        assert_eq!(
            sizes(&group_pins(view((70.0, 5.0), 1.0), at(70.0))),
            vec![1, 1]
        );
    }

    #[test]
    fn spacing_is_the_same_across_and_down_whatever_the_view_shape() {
        for height in [300.0, 800.0, 2000.0] {
            let shape = PinArea {
                height,
                ..view((0.0, 0.0), 2.0)
            };
            let east = screen_point(&shape, 0.0, 0.1);
            let north = screen_point(&shape, 0.1, 0.0);
            assert!((east.0 + north.1).abs() < 0.01, "{east:?} {north:?}");
        }
    }

    #[test]
    fn places_either_side_of_the_date_line_are_neighbours() {
        let pins = group_pins(
            view((-17.0, 180.0), 1.0),
            points(&[(-17.0, 179.99), (-17.0, -179.99)]),
        );
        assert_eq!(sizes(&pins), vec![2]);
    }

    #[test]
    fn a_place_off_screen_never_anchors_the_pin_of_one_on_screen() {
        // A degree is 400 points across: -0.55 is 20 points off the left
        // edge, -0.46 is 16 points inside it, 36 points apart.
        let pins = map_pins_for(view((0.0, 0.0), 1.0), &[(0.0, -0.55), (0.0, -0.46)]);
        assert_eq!(sizes(&pins), vec![2]);
        assert_eq!(pins[0].ids, ["p1", "p0"]);
        assert_eq!(pins[0].longitude, -0.46);
    }

    fn map_pins_for(area: PinArea, places: &[(f64, f64)]) -> Vec<PinGroup> {
        group_pins(area, points(places))
    }

    #[test]
    fn impossible_places_are_left_out() {
        let pins = group_pins(
            view((0.0, 0.0), 360.0),
            points(&[(f64::NAN, 0.0), (91.0, 0.0), (0.0, 181.0)]),
        );
        assert!(pins.is_empty());
    }

    #[test]
    fn no_two_pins_are_drawn_close_enough_to_overlap() {
        let scatter: Vec<(f64, f64)> = (0..300)
            .map(|i| {
                let i = i as f64;
                (
                    51.0 + (i * 0.731).sin() * 2.0,
                    -0.1 + (i * 1.37).cos() * 3.0,
                )
            })
            .collect();
        for delta in [0.5, 4.0, 40.0] {
            let shown = view((51.0, -0.1), delta);
            let pins = group_pins(shown, points(&scatter));
            assert_eq!(pins.iter().map(|p| p.ids.len()).sum::<usize>(), 300);
            let at: Vec<(f64, f64)> = pins
                .iter()
                .map(|p| screen_point(&shown, p.latitude, p.longitude))
                .collect();
            for (i, a) in at.iter().enumerate() {
                for b in &at[i + 1..] {
                    assert!((a.0 - b.0).hypot(a.1 - b.1) >= PIN_SEPARATION_POINTS);
                }
            }
        }
    }
}
