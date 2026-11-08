//! Checks of the installer: the bundle's settings in `app/tauri.conf.json`, and the hooks in
//! `app/windows/installer-hooks.nsh` that Tauri's NSIS template inserts into 1.0's
//! installer and uninstaller (07 §11). No NSIS runs here: these tests pin what the config
//! and the script say, and the whole path from 0.9.7 is tried on a spare Windows user
//! (docs/release.md).

use std::fmt::Write as _;

use serde_json::Value;

const HOOKS: &str = include_str!("../windows/installer-hooks.nsh");
const CONFIG: &str = include_str!("../tauri.conf.json");

/// electron-builder's namespace for the UUIDs it names installs by
/// (`app-builder-lib`, `NsisTarget`, `ELECTRON_BUILDER_NS_UUID`).
const ELECTRON_BUILDER_NAMESPACE: [u8; 16] = [
    0x50, 0xe0, 0x65, 0xbc, 0x31, 0x34, 0x11, 0xe6, 0x9b, 0xab, 0x38, 0xc9, 0x86, 0x2b, 0xda, 0xf3,
];

/// The lines NSIS reads, without comments and blank lines.
fn code(text: &'static str) -> impl Iterator<Item = &'static str> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with(';'))
}

/// The lines of one macro of the hooks, whatever its parameters.
fn macro_body(name: &str) -> Vec<&'static str> {
    let start = format!("!macro {name}");
    let with_parameters = format!("{start} ");
    code(HOOKS)
        .skip_while(|line| *line != start && !line.starts_with(&with_parameters))
        .skip(1)
        .take_while(|line| *line != "!macroend")
        .collect()
}

/// The value of one `!define` of the hooks.
fn define(name: &str) -> &'static str {
    let start = format!("!define {name} \"");
    code(HOOKS)
        .find_map(|line| line.strip_prefix(start.as_str())?.strip_suffix('"'))
        .unwrap_or_else(|| panic!("no !define {name}"))
}

/// SHA-1 (FIPS 180-4), for the name-based UUID below only.
#[allow(
    clippy::many_single_char_names,
    reason = "a to e and f, k are the names FIPS 180-4 gives them"
)]
fn sha1(data: &[u8]) -> [u8; 20] {
    let mut state: [u32; 5] = [
        0x6745_2301,
        0xefcd_ab89,
        0x98ba_dcfe,
        0x1032_5476,
        0xc3d2_e1f0,
    ];
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    let bits = u64::try_from(data.len()).unwrap() * 8;
    message.extend_from_slice(&bits.to_be_bytes());
    // The padding makes the length a multiple of 64, so no bytes are left over
    for block in message.as_chunks::<64>().0 {
        let mut words = [0_u32; 80];
        for (word, bytes) in words.iter_mut().zip(block.as_chunks::<4>().0) {
            *word = u32::from_be_bytes(*bytes);
        }
        for i in 16..80 {
            words[i] = (words[i - 3] ^ words[i - 8] ^ words[i - 14] ^ words[i - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = state;
        for (i, word) in words.iter().enumerate() {
            let (f, k) = match i {
                0..20 => ((b & c) | (!b & d), 0x5a82_7999),
                20..40 => (b ^ c ^ d, 0x6ed9_eba1),
                40..60 => ((b & c) | (b & d) | (c & d), 0x8f1b_bcdc),
                _ => (b ^ c ^ d, 0xca62_c1d6),
            };
            let next = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(*word);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = next;
        }
        for (value, add) in state.iter_mut().zip([a, b, c, d, e]) {
            *value = value.wrapping_add(add);
        }
    }
    let mut digest = [0_u8; 20];
    for (bytes, value) in digest.as_chunks_mut::<4>().0.iter_mut().zip(state) {
        *bytes = value.to_be_bytes();
    }
    digest
}

/// A name-based UUID of version 5 (RFC 9562, 5.5), as electron-builder makes it.
fn uuid_v5(namespace: [u8; 16], name: &str) -> String {
    let mut input = namespace.to_vec();
    input.extend_from_slice(name.as_bytes());
    let mut bytes = [0_u8; 16];
    bytes.copy_from_slice(&sha1(&input)[..16]);
    bytes[6] = (bytes[6] & 0x0f) | 0x50;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let mut hex = String::new();
    for byte in bytes {
        write!(hex, "{byte:02x}").unwrap();
    }
    format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    )
}

#[test]
fn sha1_gives_the_digests_of_fips_180s_examples() {
    let hex = |digest: [u8; 20]| {
        digest.iter().fold(String::new(), |mut text, byte| {
            write!(text, "{byte:02x}").unwrap();
            text
        })
    };
    assert_eq!(
        hex(sha1(b"abc")),
        "a9993e364706816aba3e25717850c26c9cd0d89d"
    );
    assert_eq!(
        hex(sha1(
            b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
        )),
        "84983e441c3bd26ebaae4aa1f95129e5e54670f1"
    );
}

// spec: 07 P10, 07 P11
#[test]
fn the_installer_takes_these_hooks() {
    let config: Value = serde_json::from_str(CONFIG).unwrap();
    assert_eq!(
        config["bundle"]["windows"]["nsis"]["installerHooks"],
        "./windows/installer-hooks.nsh"
    );
    // UTF-8 for the Russian texts, which Tauri's makensis reads as such; no BOM
    assert!(!HOOKS.starts_with('\u{feff}'));
}

// spec: 07 P10
#[test]
fn the_hooks_find_0_9_by_the_name_electron_builder_gives_its_install() {
    // The same name is on the uninstall entry of the owner's 0.9.7 install (read
    // 2026-11-08), and every 0.9.x had the app id `cs2casualenjoyer`.
    assert_eq!(
        define("CE_LEGACY_ID"),
        uuid_v5(ELECTRON_BUILDER_NAMESPACE, "cs2casualenjoyer")
    );
    assert_eq!(
        define("CE_LEGACY_UNINSTALL_KEY"),
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall\${CE_LEGACY_ID}"
    );
    assert_eq!(define("CE_LEGACY_INSTALL_KEY"), r"Software\${CE_LEGACY_ID}");
}

// spec: 07 P10, 07 P5
#[test]
fn the_old_app_goes_only_through_its_own_uninstaller_and_its_data_stays() {
    let body = macro_body("CE_RemoveLegacy");
    // A copy out of 0.9's folder, so that the folder goes whole; silent, as the user was
    // asked already; the install the entry belongs to, the one for all users with the
    // administrator rights Windows asks for; `--updated` keeps the data folder whatever
    // the build; and `_?=` last, so that the run waited for is the one doing the work.
    for line in [
        r#"CopyFiles /SILENT /FILESONLY "$R1" "$PLUGINSDIR\legacy-uninstall.exe""#,
        r#"ExecWait '"$PLUGINSDIR\legacy-uninstall.exe" /S /currentuser --updated _?=$R2' $R3"#,
        r#"ExecShellWait "runas" "$PLUGINSDIR\legacy-uninstall.exe" "/S /allusers --updated _?=$R2""#,
    ] {
        assert!(body.contains(&line), "{line}");
    }
    // Removed means the entry is gone afterwards, whatever the exit code
    assert_eq!(
        body[body.len() - 5..],
        [
            "ClearErrors",
            r#"ReadRegStr $R0 ${root} "${CE_LEGACY_UNINSTALL_KEY}" "UninstallString""#,
            r#"${If} $R0 == """#,
            "StrCpy $R4 1",
            "${EndIf}",
        ]
    );
    // Nothing asks for the data folder to go, and the registry is read only for 0.9's
    // own entry and key
    assert!(!code(HOOKS).any(|line| line.contains("--delete-app-data")));
    for read in code(HOOKS).filter(|line| line.starts_with("ReadRegStr ")) {
        let words: Vec<_> = read.split_whitespace().collect();
        assert!(["HKCU", "HKLM", "${root}"].contains(&words[2]), "{read}");
        assert!(
            [
                r#""${CE_LEGACY_UNINSTALL_KEY}""#,
                r#""${CE_LEGACY_INSTALL_KEY}""#
            ]
            .contains(&words[3]),
            "{read}"
        );
    }
}

// spec: 07 P10
#[test]
fn the_installer_asks_before_removing_0_9_and_stops_on_no_or_when_0_9_stays() {
    let body = macro_body("NSIS_HOOK_PREINSTALL");
    let at = |line: &str| {
        body.iter()
            .position(|found| *found == line)
            .unwrap_or_else(|| panic!("no line {line}"))
    };
    // 0.9 for this user and for all users
    at(r#"ReadRegStr $8 HKCU "${CE_LEGACY_UNINSTALL_KEY}" "UninstallString""#);
    at(r#"ReadRegStr $9 HKLM "${CE_LEGACY_UNINSTALL_KEY}" "UninstallString""#);
    // The question, with no /SD, so that it shows in the silent install 0.9's updater
    // runs; No stops the install
    let question = at(
        r#"${IfNot} ${Cmd} `MessageBox MB_YESNO|MB_ICONQUESTION|MB_TOPMOST|MB_SETFOREGROUND "$6" IDYES`"#,
    );
    assert!(!body[question].contains("/SD"));
    assert_eq!(body[question + 1], "Abort");
    // Only then the removals, of either install
    assert!(question < at("!insertmacro CE_RemoveLegacy HKCU currentuser"));
    assert!(question < at("!insertmacro CE_RemoveLegacy HKLM allusers"));
    // A 0.9 left in place stops the install too, with a message
    let left = at(r#"MessageBox MB_OK|MB_ICONEXCLAMATION|MB_TOPMOST|MB_SETFOREGROUND "$6""#);
    assert_eq!(body[left + 1], "Abort");
    // Both texts in Russian and in English, by the installer's language
    assert_eq!(
        body.iter()
            .filter(|line| **line == "${If} $LANGUAGE == 1049")
            .count(),
        2
    );
    for words in [
        "Удалить её сейчас?",
        "Remove it now?",
        "Windows попросит права администратора",
        "Windows will ask for administrator rights",
        "не удалилась, поэтому 1.0 не установлена",
        "was not removed, so 1.0 is not installed",
    ] {
        assert!(HOOKS.contains(words), "{words}");
    }
}

// spec: 07 P11, 07 U8, 07 U9
#[test]
fn after_the_old_updater_installs_1_0_it_starts_only_if_the_user_said_yes() {
    assert_eq!(
        macro_body("NSIS_HOOK_POSTINSTALL"),
        [
            "${If} ${Silent}",
            "ClearErrors",
            r#"${GetOptions} $CMDLINE "--force-run" $R0"#,
            "${IfNot} ${Errors}",
            r#"nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" """#,
            "${EndIf}",
            "${EndIf}",
        ]
    );
}

// spec: 07 P1, 07 P2, 07 P7, 07 P8
#[test]
fn the_bundle_is_one_installer_for_this_user_in_english_or_russian_with_the_program_alone() {
    let config: Value = serde_json::from_str(CONFIG).unwrap();
    assert_eq!(config["productName"], "Casual Enjoyer");
    assert_eq!(config["identifier"], "io.github.skik4.cs2casualenjoyer");
    let bundle = &config["bundle"];
    assert_eq!(bundle["active"], true);
    assert_eq!(bundle["targets"], serde_json::json!(["nsis"]));
    let nsis = &bundle["windows"]["nsis"];
    assert_eq!(nsis["installMode"], "currentUser");
    // NSIS picks the system's language among these, with no picker shown
    assert_eq!(nsis["languages"], serde_json::json!(["English", "Russian"]));
    assert_eq!(nsis["displayLanguageSelector"], false);
    // Tauri's own pages (the owner, 2026-11-08): no template of our own, no Start menu
    // folder page
    assert!(nsis.get("template").is_none());
    assert!(nsis.get("startMenuFolder").is_none());
    // The program alone, with no resources or programs beside it
    assert!(bundle.get("resources").is_none());
    assert!(bundle.get("externalBin").is_none());
    assert!(bundle.get("fileAssociations").is_none());
}

// spec: 07 P5, 07 P13
#[test]
fn uninstalling_takes_the_webview_cache_and_the_data_only_when_asked_and_an_update_nothing() {
    use casual_adapters::data_dir::{
        APP_FOLDER_NAME, DATA_FOLDER_NAME, LEGACY_FOLDER_NAME, WEBVIEW_FOLDER_NAME,
    };
    // The folders the app itself uses (data_dir.rs), so the two cannot drift apart
    let app = format!(r"$LOCALAPPDATA\{APP_FOLDER_NAME}");
    let webview = format!(r#"RmDir /r "{app}\{WEBVIEW_FOLDER_NAME}""#);
    let data = format!(r#"RmDir /r "{app}\{DATA_FOLDER_NAME}""#);
    let legacy = format!(r#"RmDir /r "$APPDATA\{LEGACY_FOLDER_NAME}""#);
    let folder = format!(r#"RmDir "{app}""#);
    assert_eq!(
        macro_body("NSIS_HOOK_POSTUNINSTALL"),
        [
            "${If} $UpdateMode <> 1",
            "SetShellVarContext current",
            webview.as_str(),
            "${If} $DeleteAppDataCheckboxState = 1",
            data.as_str(),
            legacy.as_str(),
            "${EndIf}",
            folder.as_str(),
            "${EndIf}",
        ]
    );
}
