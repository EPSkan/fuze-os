use super::*;

#[test]
fn language_follows_posix_precedence_and_preserves_variants() {
    let env = |pairs: &[(&str, &str)]| {
        language(|name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.to_string())
        })
    };
    assert_eq!(env(&[("LANG", "fr_BE.UTF-8")]), "fr-BE");
    assert_eq!(
        env(&[("LANG", "fr_BE.UTF-8"), ("LC_ALL", "de_DE")]),
        "de-DE"
    );
    assert_eq!(
        env(&[("LC_ALL", ""), ("LC_MESSAGES", "fr_FR"), ("LANG", "nl_BE")]),
        "fr-FR"
    );
    assert_eq!(env(&[]), "en");
    assert_eq!(env(&[("LANG", "C.UTF-8")]), "en");
    assert_eq!(env(&[("LC_ALL", "POSIX")]), "en");
    assert_eq!(env(&[("LANG", "../../fr")]), "en");
    assert_eq!(env(&[("LANG", "sr_RS.UTF-8@latin")]), "sr-Latn-RS");
    assert_eq!(env(&[("LANG", "de_DE@euro")]), "de-DE");
    assert!(!valid_code("42-US"));
    let available = vec![
        json!({"code":"en"}),
        json!({"code":"fr"}),
        json!({"code":"pt-BR"}),
        json!({"code":"zh-Hant"}),
    ];
    assert_eq!(
        matching_language("fr-BE", &available).as_deref(),
        Some("fr")
    );
    assert_eq!(
        matching_language("pt-BR", &available).as_deref(),
        Some("pt-BR")
    );
    assert_eq!(
        matching_language("zh-Hant-TW", &available).as_deref(),
        Some("zh-Hant")
    );
    assert_eq!(matching_language("nl-BE", &available), None);
}

#[test]
fn corrupt_catalogs_fail_and_missing_keys_keep_the_source() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fr.json");
    assert!(Catalog::read(&path, "fr").is_err());
    for text in [
        "{",
        r#"{"Search":42}"#,
        r#"{"$meta":{"code":"fr","name":"Français","direction":"rtl","plural":{"one":["mod","n",0]}}}"#,
    ] {
        std::fs::write(&path, text).unwrap();
        assert!(Catalog::read(&path, "fr").is_err());
    }
    std::fs::write(&path, r#"{"$meta":{"code":"fr","name":"Français","direction":"ltr","plural":{}},"Search":"Rechercher"}"#).unwrap();
    let catalog = Catalog::read(&path, "fr").unwrap();
    assert_eq!(catalog.tr("Search"), "Rechercher");
    assert_eq!(catalog.tr("Missing"), "Missing");
}

#[test]
fn interpolation_preserves_user_data_and_allows_reordering() {
    assert_eq!(
        interpolate(
            "{second}: {first}",
            &[("first", "{second}".into()), ("second", "été".into())]
        ),
        "été: {second}"
    );
    assert_eq!(interpolate("{missing}", &[]), "{missing}");
}

#[test]
fn translated_plural_categories_and_english_fallback_are_independent() {
    let french = Catalog {
        language: "fr".into(),
        metadata: json!({"plural":{"one":["le","n",1]}}),
        messages: HashMap::from([(
            "{count} core".into(),
            json!({"one":"{count} cœur", "other":"{count} cœurs"}),
        )]),
    };
    for count in [0, 1, 2, 100] {
        assert_eq!(
            french.plural("{count} core", "{count} cores", count),
            format!("{count} {}", if count <= 1 { "cœur" } else { "cœurs" })
        );
        assert_eq!(
            english().plural("{count} core", "{count} cores", count),
            format!("{count} {}", if count == 1 { "core" } else { "cores" })
        );
    }
}
