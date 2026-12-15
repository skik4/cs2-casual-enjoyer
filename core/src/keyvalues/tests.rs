use super::*;

// spec: 05 §3
#[test]
fn parses_nested_blocks_escapes_and_comments() {
    let block = parse(
        r#"
        // Steam's own header comment
        "libraryfolders"
        {
            "0"
            {
                "path"      "D:\\Steam Library"
                "label"     "say \"hi\"\tthere\nnow \q"
                bare        word
            }
        }
        "#,
    );
    let library = block.block("libraryfolders").unwrap().block("0").unwrap();
    assert_eq!(library.text("path"), Some(r"D:\Steam Library"));
    assert_eq!(library.text("label"), Some("say \"hi\"\tthere\nnow q"));
    assert_eq!(library.text("bare"), Some("word"));
}

// spec: 05 §3
#[test]
fn keys_ignore_case_and_the_later_of_two_wins() {
    let block = parse(r#""AppState" { "installdir" "first" "InstallDir" "second" }"#);
    assert_eq!(
        block.block("appstate").unwrap().text("INSTALLDIR"),
        Some("second")
    );
}

// spec: 05 §3
#[test]
fn tolerates_broken_input() {
    let block = parse(r#""a" { "b" "c" "d" { "e" "#);
    let a = block.block("a").unwrap();
    assert_eq!(a.text("b"), Some("c"));
    assert_eq!(a.block("d").map(|d| d.text("e")), Some(None));
    assert_eq!(parse("} } { \"x\""), Block::default());
    assert_eq!(parse(""), Block::default());
}

const LIBRARIES: &str = r#"
"libraryfolders"
{
    "0"
    {
        "path"  "C:\\Program Files (x86)\\Steam"
        "apps" { "228980" "1" }
    }
    "1"
    {
        "path"  "E:\\SteamLibrary"
        "apps" { "730" "35000000000" }
    }
    "2"     "F:\\OldLibrary"
    "contentstatsid"  "123"
    "3"
    {
        "label" "no path"
    }
    "4"
    {
        "path"  "c:/program files (x86)/steam/"
    }
}
"#;

// spec: 05 §3
#[test]
fn the_library_that_lists_cs2_comes_first_then_steams_folder_then_the_rest() {
    assert_eq!(
        libraries(r"C:\Program Files (x86)\Steam", Some(LIBRARIES)),
        vec![
            r"E:\SteamLibrary".to_owned(),
            r"C:\Program Files (x86)\Steam".to_owned(),
            r"F:\OldLibrary".to_owned(),
        ]
    );
}

// spec: 05 §3
#[test]
fn without_libraryfolders_steams_folder_is_the_only_library() {
    assert_eq!(libraries(r"D:\Steam", None), vec![r"D:\Steam".to_owned()]);
    assert_eq!(
        libraries(r"D:\Steam", Some("broken {")),
        vec![r"D:\Steam".to_owned()]
    );
}

// spec: 05 §3
#[test]
fn the_folder_a_manifest_names_or_cs2s_usual_one() {
    assert_eq!(
        install_dir(r#""AppState" { "appid" "730" "installdir" "CS2 Here" }"#),
        "CS2 Here"
    );
    assert_eq!(
        install_dir(r#""AppState" { "appid" "730" }"#),
        DEFAULT_INSTALL_DIR
    );
    assert_eq!(install_dir("not a manifest"), DEFAULT_INSTALL_DIR);
}

/// A `loginusers.vdf` with these accounts, each an account id and its own keys, as Steam
/// writes it; the ids are made up.
fn loginusers(accounts: &[(&str, &str)]) -> String {
    use std::fmt::Write as _;
    let mut text = String::from("\"users\"\n{\n");
    for (id, keys) in accounts {
        let _ = write!(
            text,
            "\t\"{id}\"\n\t{{\n\t\t\"AccountName\"\t\t\"name\"\n{keys}\t}}\n"
        );
    }
    text.push_str("}\n");
    text
}

// spec: 02 SI-7
#[test]
fn the_account_steam_last_signed_in_with_is_the_only_one_else_the_most_recent_else_the_latest() {
    const A: &str = "76561198000000001";
    const B: &str = "76561198000000002";
    let id = |text: &str| SteamId64::parse(text);
    // One account, as the owner's file holds it: no MostRecent key needed.
    assert_eq!(
        last_account(&loginusers(&[(A, "\t\t\"timestamp\"\t\t\"5\"\n")])),
        id(A)
    );
    // Of several, the one marked MostRecent.
    let marked = loginusers(&[
        (
            A,
            "\t\t\"MostRecent\"\t\t\"0\"\n\t\t\"Timestamp\"\t\t\"9\"\n",
        ),
        (
            B,
            "\t\t\"MostRecent\"\t\t\"1\"\n\t\t\"Timestamp\"\t\t\"5\"\n",
        ),
    ]);
    assert_eq!(last_account(&marked), id(B));
    // Else the latest timestamp, its key in any case.
    let stamped = loginusers(&[
        (A, "\t\t\"timestamp\"\t\t\"9\"\n"),
        (B, "\t\t\"Timestamp\"\t\t\"5\"\n"),
    ]);
    assert_eq!(last_account(&stamped), id(A));
    // Two marked, a tie, or nothing to tell them apart: none.
    for keys in [
        (
            "\t\t\"MostRecent\"\t\t\"1\"\n",
            "\t\t\"MostRecent\"\t\t\"1\"\n",
        ),
        (
            "\t\t\"Timestamp\"\t\t\"5\"\n",
            "\t\t\"Timestamp\"\t\t\"5\"\n",
        ),
        ("", ""),
    ] {
        assert_eq!(last_account(&loginusers(&[(A, keys.0), (B, keys.1)])), None);
    }
    // No file content, no users block, or keys that are no SteamID64: none.
    assert_eq!(last_account(""), None);
    assert_eq!(last_account("\"other\" { }"), None);
    assert_eq!(last_account(&loginusers(&[("12345", "")])), None);
}
