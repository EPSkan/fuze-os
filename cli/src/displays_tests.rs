use super::*;

#[test]
fn rotations_keep_the_picture_unreflected_and_its_logical_size_correct() {
    let acme = monitor();
    for (rotation, width, height) in [
        (0, 1600, 900),
        (90, 900, 1600),
        (180, 1600, 900),
        (270, 900, 1600),
    ] {
        let rules = set(
            &[],
            &acme,
            Change {
                rotation: Some(rotation),
                scale: Some(1.6),
                ..Change::default()
            },
            1,
        )
        .unwrap();
        let listed = listing(std::slice::from_ref(&acme), &rules);
        assert_eq!(listed[0]["rotation"], rotation);
        assert_eq!(listed[0]["width"], width);
        assert_eq!(listed[0]["height"], height);
        assert!(without_rule(&rules, &acme).is_empty());
    }
    for rotation in [6, 45, 360, u16::MAX] {
        assert!(
            set(
                &[],
                &acme,
                Change {
                    rotation: Some(rotation),
                    ..Change::default()
                },
                1
            )
            .is_err()
        );
    }
}

fn monitor() -> Json {
    json!({
        "name": "DP-1",
        "description": "Acme Wide 123",
        "width": 2560,
        "height": 1440,
        "scale": 1.0,
        "availableModes": ["2560x1440@59.95Hz", "1920x1080@60.00Hz"],
    })
}

#[test]
fn twin_screens_go_by_connector() {
    let twin = |name| json!({ "name": name, "description": "QEMU Monitor" });
    let screens = screens(vec![twin("Virtual-1"), twin("Virtual-2"), monitor()], &[]);
    let keys: Vec<&str> = screens.iter().map(|screen| key(screen).1).collect();
    assert_eq!(keys, ["Virtual-1", "Virtual-2", "Acme Wide 123"]);
    assert_eq!(find(&screens, "Virtual-2").unwrap()["name"], "Virtual-2");
}

#[test]
fn a_named_rule_stays_named_when_a_twin_disconnects() {
    let acme = monitor();
    let twin = |name| {
        let mut screen = acme.clone();
        screen["name"] = json!(name);
        screen
    };
    let both = screens(vec![twin("DP-1"), twin("DP-2")], &[]);
    let rules = set(
        &[],
        &both[0],
        Change {
            scale: Some(1.25),
            rotation: Some(90),
            ..Change::default()
        },
        2,
    )
    .unwrap();
    let remaining = screens(vec![twin("DP-1")], &rules);
    let listed = listing(&remaining, &rules);
    assert_eq!(listed[0]["key"], "DP-1");
    assert_eq!(listed[0]["scale"], 1.25);
    assert_eq!(listed[0]["rotation"], 90);
    let updated = set(
        &rules,
        &remaining[0],
        Change {
            rotation: Some(180),
            ..Change::default()
        },
        1,
    )
    .unwrap();
    assert_eq!(updated.len(), 1);
    assert_eq!(updated[0]["name"], "DP-1");
    assert!(updated[0].get("description").is_none());
    assert!(without_rule(&updated, &remaining[0]).is_empty());
}

#[test]
fn an_identifiable_screen_keeps_its_settings_on_another_port() {
    let mut acme = monitor();
    let rules = [
        json!({ "description": "Acme Wide 123", "scale": 1.25, "rotation": 270, "position": "0x300" }),
    ];
    acme["name"] = json!("DP-4");
    let listed = listing(&screens(vec![acme], &rules), &rules);
    assert_eq!(listed[0]["key"], "Acme Wide 123");
    assert_eq!(listed[0]["scale"], 1.25);
    assert_eq!(listed[0]["rotation"], 270);
    assert_eq!(listed[0]["y"], 300);
}

#[test]
fn set_validates_against_the_screen() {
    let change = |mode: Option<&str>, scale: Option<f64>| Change {
        mode: mode.map(str::to_owned),
        scale,
        ..Change::default()
    };
    let rules = set(
        &[],
        &monitor(),
        change(Some("1920x1080@60.00Hz"), Some(1.25)),
        2,
    )
    .unwrap();
    assert_eq!(
        rules,
        vec![json!({ "description": "Acme Wide 123", "mode": "1920x1080@60.00", "scale": 1.25 })]
    );
    assert!(set(&[], &monitor(), change(Some("800x600@60Hz"), None), 2).is_err());
    assert!(set(&[], &monitor(), change(None, Some(1.5)), 2).is_err());
    let updated = set(&rules, &monitor(), change(None, Some(1.0)), 2).unwrap();
    assert_eq!(updated.len(), 1);
    assert_eq!(updated[0]["scale"], 1.0);
}

#[test]
fn the_last_screen_in_use_stays_on() {
    let off = Change {
        enabled: Some(false),
        ..Change::default()
    };
    assert!(set(&[], &monitor(), off, 1).is_err());
    let off = Change {
        enabled: Some(false),
        ..Change::default()
    };
    assert_eq!(set(&[], &monitor(), off, 2).unwrap()[0]["enabled"], false);
}

#[test]
fn a_screen_mirrors_one_that_shows_its_own_picture() {
    let virtual_screen = json!({ "name": "HEADLESS-2", "description": "" });
    let acme = monitor();
    let mirror = |target| Change {
        mirror: Some(target),
        ..Change::default()
    };
    let rules = set(&[], &virtual_screen, mirror(Some(&acme)), 2).unwrap();
    assert_eq!(rules[0]["mirror"], "desc:Acme Wide 123");
    assert_eq!(
        listing(std::slice::from_ref(&virtual_screen), &rules)[0]["mirror"],
        "Acme Wide 123"
    );
    assert!(set(&[], &acme, mirror(Some(&acme)), 2).is_err());
    // No chains: a mirror is never mirrored, and a mirrored screen mirrors nothing.
    assert!(set(&rules, &acme, mirror(Some(&virtual_screen)), 2).is_err());
    let third = json!({ "name": "HEADLESS-3", "description": "" });
    assert!(set(&rules, &third, mirror(Some(&virtual_screen)), 3).is_err());
    assert!(
        set(&rules, &virtual_screen, mirror(None), 2).unwrap()[0]
            .get("mirror")
            .is_none()
    );
}

#[test]
fn listing_merges_screens_and_rules() {
    let rules = [json!({ "description": "Acme Wide 123", "scale": 1.6, "position": "0x-900" })];
    let list = listing(&[monitor()], &rules);
    assert_eq!(list[0]["scale"], 1.6);
    assert_eq!(
        (list[0]["x"].clone(), list[0]["y"].clone()),
        (json!(0), json!(-900))
    );
    assert_eq!(
        (list[0]["width"].clone(), list[0]["height"].clone()),
        (json!(1600), json!(900))
    );
    assert_eq!(list[0]["mode"], "2560x1440");
    assert_eq!(list[0]["modes"][1], "1920x1080@60.00");
    assert_eq!(without_rule(&rules, &monitor()).len(), 0);
}

#[test]
fn arrange_places_every_screen_from_the_top_left() {
    let virtual_screen = json!({ "name": "HEADLESS-2", "description": "", "width": 1920, "height": 1080, "scale": 1.0 });
    let rules = [json!({ "description": "Acme Wide 123", "scale": 1.25 })];
    let list = arrange(&rules, &[(&monitor(), 0, 0), (&virtual_screen, -1920, 200)]);
    assert_eq!(
        list,
        vec![
            json!({ "description": "Acme Wide 123", "scale": 1.25, "position": "1920x0" }),
            json!({ "name": "HEADLESS-2", "position": "0x200" }),
        ]
    );
    assert_eq!(
        find(std::slice::from_ref(&virtual_screen), "HEADLESS-2"),
        Ok(&virtual_screen)
    );
    assert_eq!(parse_position("-1920x200"), Some((-1920, 200)));
}

#[test]
fn rules_name_screens_as_the_shell_and_the_compositor_do() {
    let cases: Json =
        serde_json::from_str(include_str!("../../test/unit.d/shell/screen-cases.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let rules = case["entries"].as_array().unwrap();
        let screens = screens(case["screens"].as_array().unwrap().clone(), rules);
        for (screen, expected) in screens.iter().zip(case["expected"].as_array().unwrap()) {
            let expected = expected.as_u64().map(|index| &rules[index as usize]);
            let found = rule_for(rules, screen);
            assert_eq!(found, expected, "{}: {}", case["case"], screen["name"]);
        }
    }
}

#[test]
fn a_screen_that_changes_size_pushes_its_neighbours() {
    let laptop = json!({
        "name": "eDP-1", "description": "Lenovo 0x403D", "width": 1920, "height": 1200,
        "scale": 1.0, "x": 0, "y": 0, "availableModes": ["1920x1200@60.03Hz"],
    });
    let tv = json!({
        "name": "HDMI-A-1", "description": "AML TV", "width": 3840, "height": 2160,
        "scale": 2.0, "x": 768, "y": 0, "availableModes": ["3840x2160@60.00Hz"],
    });
    let monitors = [laptop.clone(), tv];
    let rules = arrange(&[], &[(&laptop, 0, 0), (&monitors[1], 768, 0)]);
    let rules = set(
        &rules,
        &laptop,
        Change {
            scale: Some(2.5),
            ..Change::default()
        },
        2,
    )
    .unwrap();
    let change = Change {
        scale: Some(4.0 / 3.0),
        ..Change::default()
    };
    let before = rules.clone();
    let rules = reflow(
        &monitors,
        &before,
        set(&before, &laptop, change, 2).unwrap(),
        &laptop,
    );
    let listed = listing(&monitors, &rules);
    assert_eq!(
        (listed[0]["x"].clone(), listed[0]["width"].clone()),
        (json!(0), json!(1440))
    );
    assert_eq!(listed[1]["x"], 1440);

    // A screen on the left stays where it is.
    let rules = arrange(&[], &[(&monitors[1], 0, 0), (&laptop, 1920, 0)]);
    let change = Change {
        scale: Some(1.5),
        ..Change::default()
    };
    let rules = reflow(
        &monitors,
        &rules,
        set(&rules, &laptop, change, 2).unwrap(),
        &laptop,
    );
    assert_eq!(listing(&monitors, &rules)[1]["x"], 0);
}

#[test]
fn a_panel_turned_off_by_its_lid_gives_no_position_to_anyone() {
    let panel = json!({
        "name": "eDP-1", "description": "Lenovo 0x403D", "width": 1920, "height": 1200,
        "scale": 1.0, "x": 0, "y": 0, "disabled": true, "availableModes": ["1920x1200@60.03Hz"],
    });
    let external = json!({
        "name": "DP-2", "description": "RTK", "width": 3840, "height": 2400,
        "scale": 2.0, "x": 0, "y": 0, "disabled": false, "availableModes": ["3840x2400@59.99Hz"],
    });
    let monitors = [panel, external];
    let change = Change {
        scale: Some(2.5),
        ..Change::default()
    };
    let rules = set(&[], &monitors[1], change, 1).unwrap();
    let rules = reflow(&monitors, &[], rules, &monitors[1]);
    assert!(rules.iter().all(|rule| rule.get("position").is_none()));
    assert_eq!(listing(&monitors, &rules)[0]["enabled"], false);
}

#[test]
fn screens_never_read_as_sharing_a_place() {
    let laptop = json!({
        "name": "eDP-1", "description": "Lenovo 0x403D", "width": 1920, "height": 1200, "scale": 1.0,
    });
    let external = json!({
        "name": "DP-2", "description": "RTK", "width": 3840, "height": 2400, "scale": 2.0,
    });
    let monitors = [laptop.clone(), external.clone()];
    let rules = arrange(&[], &[(&laptop, 0, 0), (&external, 0, 0)]);
    assert!(crowded(stored(&monitors, &rules)));
    assert_eq!(listing(&monitors, &rules)[0]["x"], 0);
    assert_eq!(listing(&monitors, &rules)[1]["x"], 1920);

    let touching = arrange(&[], &[(&laptop, 0, 0), (&external, 1920, 0)]);
    assert!(!crowded(stored(&monitors, &touching)));

    let mut mirror = rules.clone();
    mirror[1]["mirror"] = json!("eDP-1");
    assert!(!crowded(stored(&monitors, &mirror)));
}

fn edid(primaries: [u8; 10], blocks: &[&[u8]]) -> Vec<u8> {
    let mut edid = vec![0; 256];
    edid[25..35].copy_from_slice(&primaries);
    edid[128] = 2;
    let mut at = 132;
    for block in blocks {
        edid[at..at + block.len()].copy_from_slice(block);
        at += block.len();
    }
    edid[130] = at as u8;
    edid
}

const SRGB: [u8; 10] = [0xee, 0x91, 0xa3, 0x54, 0x4c, 0x99, 0x26, 0x0f, 0x50, 0x54];
const P3: [u8; 10] = [0x00, 0x00, 0xae, 0x51, 0x45, 0xa8, 0x26, 0x0f, 0x50, 0x54];
const BT2020: &[u8] = &[0xe3, 5, 0xc0, 0];
const PQ: &[u8] = &[0xe6, 6, 5, 1, 0x69, 0x69, 0x4f];

#[test]
fn wide_colors_and_hdr_are_read_apart() {
    assert_eq!(colors::wide(&edid(SRGB, &[])), None);
    assert_eq!(colors::wide(&edid(P3, &[])), Some("edid"));
    assert_eq!(colors::wide(&edid(SRGB, &[BT2020])), Some("wide"));
    assert_eq!(colors::wide(&[]), None);
    assert_eq!(colors::hdr(&edid(SRGB, &[PQ])), None);
    assert_eq!(colors::hdr(&edid(SRGB, &[BT2020])), None);
    assert_eq!(colors::hdr(&edid(SRGB, &[BT2020, PQ])), Some((486, 486)));
}

#[test]
fn a_screen_gets_only_the_colors_it_has() {
    use colors::Colors;
    let change = |colors| Change {
        colors,
        ..Change::default()
    };
    let wide = |on| {
        change(Colors {
            wide: Some(on),
            ..Colors::default()
        })
    };
    let hdr = |on| {
        change(Colors {
            hdr: Some(on),
            ..Colors::default()
        })
    };
    let white = |nits| {
        change(Colors {
            white: Some(nits),
            ..Colors::default()
        })
    };
    assert!(set(&[], &monitor(), wide(true), 1).is_err());
    assert!(set(&[], &monitor(), hdr(true), 1).is_err());

    let mut screen = monitor();
    screen["wide"] = "wide".into();
    screen["hdr_white"] = 486.into();
    screen["hdr_peak"] = 486.into();
    assert!(set(&[], &screen, white(300), 1).is_err());
    let rules = set(&[], &screen, wide(true), 1).unwrap();
    assert_eq!(rules[0]["cm"], "wide");

    let rules = set(&rules, &screen, hdr(true), 1).unwrap();
    assert_eq!(
        (&rules[0]["cm"], &rules[0]["white"]),
        (&json!("hdr"), &json!(486))
    );
    let listed = listing(&[screen.clone()], &rules);
    assert_eq!(
        (&listed[0]["hdr"], &listed[0]["wide"]),
        (&json!(true), &json!(false))
    );

    let rules = set(&rules, &screen, white(300), 1).unwrap();
    assert_eq!(rules[0]["white"], 300);
    assert!(set(&rules, &screen, white(900), 1).is_err());
    assert_eq!(
        set(&rules, &screen, wide(false), 1).unwrap()[0]["cm"],
        "hdr"
    );

    let rules = set(&rules, &screen, hdr(false), 1).unwrap();
    assert!(rules[0].get("cm").is_none() && rules[0].get("white").is_none());
}
