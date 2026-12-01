use super::*;
#[test]
fn search_never_accepts_a_stale_result() {
    let choices = vec![
        Choice {
            value: "be".into(),
            label: "Belge".into(),
            keywords: "Belgique Belgian".into(),
        },
        Choice {
            value: "de".into(),
            label: "Allemand".into(),
            keywords: "Allemagne German".into(),
        },
    ];
    assert_eq!(search(&choices, "BELGE"), vec![0]);
    assert_eq!(search(&choices, "Belgique"), vec![0]);
    assert_eq!(search(&choices, "Belgian"), vec![0]);
    assert!(search(&choices, "absent").is_empty());
}
#[test]
fn clicks_respect_the_visible_targets() {
    let targets = Targets {
        items: vec![(ratatui::layout::Rect::new(10, 5, 18, 3), Hit::Continue)],
        list_height: 0,
        logo: None,
    };
    assert!(matches!(targets.at(10, 5), Some(Hit::Continue)));
    assert!(targets.at(28, 5).is_none());
}
#[test]
fn editing_uses_characters_instead_of_utf8_bytes() {
    let mut value = "aé界z".to_string();
    let mut cursor = 2;
    insert(&mut value, &mut cursor, "ß");
    assert_eq!(value, "aéß界z");
    assert_eq!(cursor, 3);
    value.remove(byte_index(&value, cursor));
    assert_eq!(value, "aéßz");
}

#[test]
fn wheel_scrolls_the_viewport_without_waiting_for_the_selection_to_reach_an_edge() {
    let mut offset = 0;
    let mut selected = 0;
    scroll(&mut offset, &mut selected, 50, 10, true);
    assert_eq!((offset, selected), (1, 1));
    scroll(&mut offset, &mut selected, 50, 10, false);
    assert_eq!((offset, selected), (0, 1));
    for _ in 0..100 {
        scroll(&mut offset, &mut selected, 50, 10, true);
    }
    assert_eq!((offset, selected), (40, 40));
    selected = 49;
    scroll(&mut offset, &mut selected, 50, 10, false);
    assert_eq!((offset, selected), (39, 48));
    scroll(&mut offset, &mut selected, 3, 10, true);
    assert_eq!((offset, selected), (0, 2));
    scroll(&mut offset, &mut selected, 0, 10, true);
    assert_eq!((offset, selected), (0, 0));
}
