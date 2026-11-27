use super::*;

/// `gamemodes.txt` cut down from CS2 1.42.0.1 of 2026-11-23: the templates, casual's block
/// and the map groups it names, with a group commented out as CS2 has it.
const GAMEMODES: &str = r#"// DO NOT MODIFY THIS FILE

"GameModes.txt"
{
	"templates#include"
	{
		"casual"
		{
			"mg_de_cbble"		"1"
			"mg_de_inferno"		"2"
		}
		"sddhcasual"
		{
			"mg_de_cbble"		"0"
			"mg_casualalpha"	"1"
			"mg_casualsigma"	"3"
			// "mg_casualcharlie"	"4"
			"mg_hostage"		"4"
		}
	}

	"gameTypes"
	{
		"classic"
		{
			"gameModes"
			{
				"casual"
				{
					"maxplayers"		"20"
					"mapgroupsSP"
					{
						"template#include"		"casual"
					}
					// Map groups for online modesw
					"mapgroupsMP"
					{
						"template#include"		"sddhcasual"
					}
				}
				"competitive"
				{
					"mapgroupsMP"
					{
						"template#include"		"competitive"
					}
				}
			}
		}
	}

	"mapgroups"
	{
		"mg_casualalpha"
		{
			"name"					"mg_casualalpha"
			"maps"
			{
				"de_inferno"	""
				"de_mirage"		""
				"de_dust2"		""
			}
		}
		"mg_casualcharlie"
		{
			"maps"
			{
				"de_thera"	""
			}
		}
		"mg_casualsigma"
		{
			"maps"
			{
				"de_ancient_night" ""
				"de_train"		""
			}
		}
        "mg_hostage"
		{
			"maps"
			{
				"cs_office"		""
				"cs_italy"		""
				"de_dust2"		""
			}
		}
		"mg_de_cbble"
		{
			"maps"
			{
				"de_cbble"		""
			}
		}
	}
}
"#;

// spec: 05 §2.1
#[test]
fn casuals_maps_come_through_its_template_in_order_without_a_group_commented_out() {
    assert_eq!(
        rotation(GAMEMODES).unwrap(),
        [
            "de_cbble",
            "de_inferno",
            "de_mirage",
            "de_dust2",
            "de_ancient_night",
            "de_train",
            "cs_office",
            "cs_italy",
        ],
        "de_thera's group is commented out; de_dust2 keeps its first place"
    );
}

// spec: 05 §2.1
#[test]
fn a_missing_template_group_or_block_gives_no_maps() {
    let no_template = GAMEMODES.replace("\"sddhcasual\"\n\t\t{", "\"other\"\n\t\t{");
    assert_eq!(
        rotation(&no_template),
        None,
        "the template casual names is gone"
    );
    let no_mp = GAMEMODES.replace("mapgroupsMP", "mapgroupsXX");
    assert_eq!(rotation(&no_mp), None);
    let no_groups = GAMEMODES.replace("\"mapgroups\"\n", "\"groups\"\n");
    assert_eq!(rotation(&no_groups), None);
    assert_eq!(rotation(""), None);
    assert_eq!(rotation("\u{feff}not a file"), None);
}

// spec: 05 §2.1
#[test]
fn a_group_the_template_names_but_the_file_lacks_is_passed_over() {
    let lacking = GAMEMODES.replace("\"mg_hostage\"\n\t\t{", "\"mg_gone\"\n\t\t{");
    assert_eq!(
        rotation(&lacking).unwrap(),
        [
            "de_cbble",
            "de_inferno",
            "de_mirage",
            "de_dust2",
            "de_ancient_night",
            "de_train",
        ]
    );
}

const LANG: &str = "\u{feff}\"lang\" { \"Tokens\" { \"SFUI_Map_de_ancient_night\" \"Ancient\" \"SFUI_Map_de_dust2\" \"Dust II\" } }";

// spec: 05 §2.1
#[test]
fn each_file_counts_on_its_own() {
    let both = CasualMaps::read(Some(GAMEMODES), Some(LANG));
    assert!(both.from_cs2());
    assert_eq!(both.names().label("de_ancient_night"), "Ancient");
    assert_eq!(
        both.maps(["de_nuke"]).len(),
        8,
        "the rotation, not the servers shown"
    );

    let names_only = CasualMaps::read(Some("broken"), Some(LANG));
    assert!(!names_only.from_cs2());
    assert_eq!(names_only.names().label("de_dust2"), "Dust II");

    let rotation_only = CasualMaps::read(Some(GAMEMODES), None);
    assert!(rotation_only.from_cs2());
    assert_eq!(rotation_only.names().label("de_dust2"), "Dust2", "tidied");
}

// spec: 05 §2.1
#[test]
fn without_cs2s_rotation_casuals_maps_are_the_servers_shown_by_name() {
    let names_only = CasualMaps::read(None, Some(LANG));
    assert_eq!(
        names_only.maps(["de_mirage", "de_dust2", "de_ancient_night", "de_mirage"]),
        ["de_ancient_night", "de_dust2", "de_mirage"],
        "Ancient, Dust II, Mirage"
    );
    assert_eq!(CasualMaps::default().maps([]), Vec::<String>::new());
}
