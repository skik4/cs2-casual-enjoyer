//! Map names as the app shows them (04 §10.4): CS2's own, from `resource/csgo_english.txt`
//! (05 §2.1), else the code tidied.

use std::collections::HashMap;

use crate::keyvalues;

/// The prefix of a map's name in CS2's language file.
const NAME_PREFIX: &str = "SFUI_Map_";

/// The maps' names CS2 gives, by code in lower case. Empty until CS2's file is read, and
/// for good without CS2.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MapNames(HashMap<String, String>);

impl MapNames {
    /// The names of CS2's language file: `lang` → `Tokens` → `SFUI_Map_<code>`, the code
    /// compared ignoring case. A byte order mark at the start is passed over.
    #[must_use]
    pub fn read(text: &str) -> Self {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let root = keyvalues::parse(text);
        let Some(tokens) = root.block("lang").and_then(|lang| lang.block("Tokens")) else {
            return Self::default();
        };
        let mut names = HashMap::new();
        for (key, value) in tokens.entries() {
            let keyvalues::Value::Text(name) = value else {
                continue;
            };
            let Some(code) = key
                .get(..NAME_PREFIX.len())
                .filter(|prefix| prefix.eq_ignore_ascii_case(NAME_PREFIX))
                .map(|_| &key[NAME_PREFIX.len()..])
            else {
                continue;
            };
            let name = name.trim();
            if !code.is_empty() && !name.is_empty() {
                // Of two equal keys the later wins, as the parser has it.
                names.insert(code.to_ascii_lowercase(), name.to_owned());
            }
        }
        Self(names)
    }

    /// How many maps have a name.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether no map has a name.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// A map's name: CS2's, else the code tidied (04 §10.4).
    #[must_use]
    pub fn label(&self, map: &str) -> String {
        self.0
            .get(&map.to_ascii_lowercase())
            .cloned()
            .unwrap_or_else(|| tidy(map))
    }
}

/// The code without its two-letter prefix, capitalised: `de_thera` is "Thera".
#[must_use]
pub fn tidy(map: &str) -> String {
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

    const LANG: &str = "\u{feff}\r\n\"lang\"\r\n{\r\n\"Language\" \"English\"\r\n\"Tokens\"\r\n{\r\n\
        // a comment\r\n\
        \t\t\"SFUI_Map_de_dust2\"\t\t\t\"Dust II\"\r\n\
        \t\t\"SFUI_Map_de_ancient_night\"\t\"Ancient\"\r\n\
        \t\t\"sfui_map_CS_Office\"\t\t\"Office\"\r\n\
        \t\t\"SFUI_Map_de_train\"\t\t\t\"Train\"\t\t\r\n\
        \t\t\"SFUI_Mapgroup_casualalpha\"\t\"Alpha Group\"\r\n\
        \t\t\"SFUI_Map_Tooltip_Desc_Reserves\"\t\"\"\r\n\
        }\r\n}\r\n";

    // spec: 04 §10.4, 05 §2.1
    #[test]
    fn names_maps_from_cs2s_names_and_tidies_the_rest() {
        let names = MapNames::read(LANG);
        assert_eq!(names.label("de_dust2"), "Dust II");
        assert_eq!(names.label("de_ancient_night"), "Ancient");
        assert_eq!(names.label("cs_office"), "Office", "the code ignoring case");
        assert_eq!(names.label("de_train"), "Train");
        assert_eq!(
            names.label("de_thera"),
            "Thera",
            "a map with no name is tidied"
        );
        assert_eq!(names.label("ar_shoots"), "Shoots");
        assert_eq!(names.label("workshop"), "Workshop");
        assert_eq!(names.label(""), "");
        assert_eq!(
            names.len(),
            4,
            "map groups are not maps; an empty name is none"
        );
    }

    // spec: 04 §10.4, 05 §2.1
    #[test]
    fn without_cs2s_file_every_map_is_tidied() {
        for names in [MapNames::default(), MapNames::read("not a language file")] {
            assert!(names.is_empty());
            assert_eq!(names.label("de_dust2"), "Dust2");
            assert_eq!(names.label("de_ancient_night"), "Ancient_night");
        }
    }
}
