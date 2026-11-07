//! Map names as the list shows them (04 §10.4).

/// The maps with a name of their own, as 0.9.7 lists them.
const LABELS: [(&str, &str); 13] = [
    ("de_dust2", "Dust II"),
    ("de_mirage", "Mirage"),
    ("de_inferno", "Inferno"),
    ("de_nuke", "Nuke"),
    ("de_overpass", "Overpass"),
    ("de_vertigo", "Vertigo"),
    ("de_ancient", "Ancient"),
    ("de_anubis", "Anubis"),
    ("de_train", "Train"),
    ("de_cache", "Cache"),
    ("cs_office", "Office"),
    ("cs_italy", "Italy"),
    ("cs_agency", "Agency"),
];

/// A map's name: from the table, else the code without its two-letter prefix, capitalised.
#[must_use]
pub fn map_label(map: &str) -> String {
    if let Some((_, label)) = LABELS.iter().find(|(code, _)| *code == map) {
        return (*label).to_owned();
    }
    let bytes = map.as_bytes();
    let bare = if bytes.len() > 3
        && bytes[0].is_ascii_lowercase()
        && bytes[1].is_ascii_lowercase()
        && bytes[2] == b'_'
    {
        &map[3..]
    } else {
        map
    };
    let mut chars = bare.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: 04 §10.4
    #[test]
    fn names_known_maps_and_tidies_unknown_ones() {
        assert_eq!(map_label("de_dust2"), "Dust II");
        assert_eq!(map_label("cs_office"), "Office");
        assert_eq!(map_label("de_thera"), "Thera");
        assert_eq!(map_label("ar_shoots"), "Shoots");
        assert_eq!(map_label("workshop"), "Workshop");
        assert_eq!(map_label(""), "");
    }
}
