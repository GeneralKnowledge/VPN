//! Map pins that never sit on top of each other, for the server map: the
//! grouping is ForgeMap's (`forge_map::group_pins`, ixOS
//! docs/forge-map.md), which projects places onto the screen as Apple's Web
//! Mercator map draws them and groups any within `PIN_SEPARATION_POINTS`.
//! This file keeps the app's own records and its exported function.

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

impl From<PinArea> for forge_map::MapView {
    fn from(area: PinArea) -> Self {
        forge_map::MapView {
            center_latitude: area.center_latitude,
            center_longitude: area.center_longitude,
            longitude_delta: area.longitude_delta,
            width: area.width,
            height: area.height,
        }
    }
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

/// Groups `places` (most important first) into pins for the map in `area`
/// with ForgeMap: places on screen anchor pins before those off it, each
/// joins the first pin less than `PIN_SEPARATION_POINTS` from it on screen,
/// or becomes a pin of its own. Impossible coordinates are left out.
#[uniffi::export]
pub fn group_pins(area: PinArea, places: Vec<PinPlace>) -> Vec<PinGroup> {
    forge_map::group_pins(&area.into(), places, |p| Some((p.latitude, p.longitude)))
        .into_iter()
        .map(|pin| PinGroup {
            latitude: pin.latitude,
            longitude: pin.longitude,
            ids: pin.items.into_iter().map(|p| p.id).collect(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use forge_map::PIN_SEPARATION_POINTS;

    fn screen_point(view: &PinArea, latitude: f64, longitude: f64) -> (f64, f64) {
        forge_map::screen_point(&(*view).into(), latitude, longitude)
    }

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
