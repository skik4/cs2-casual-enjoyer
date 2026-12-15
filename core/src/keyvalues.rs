//! Valve's `KeyValues` text, as Steam writes `libraryfolders.vdf` and app manifests, and what
//! the app reads from those files to find CS2 (05 §3) and the account Steam last signed in
//! with (02 SI-7).

use crate::steam_id::SteamId64;

/// A value: text, or a block of keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// A quoted string or a bare word.
    Text(String),
    /// `{ ... }`.
    Block(Block),
}

/// A block's keys, in the order written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Block(Vec<(String, Value)>);

impl Block {
    /// The value under `key`, ignoring case as Steam does; of two equal keys, the later.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.0
            .iter()
            .rev()
            .find(|(name, _)| name.eq_ignore_ascii_case(key))
            .map(|(_, value)| value)
    }

    /// The text under `key`, if it is text.
    #[must_use]
    pub fn text(&self, key: &str) -> Option<&str> {
        match self.get(key)? {
            Value::Text(text) => Some(text),
            Value::Block(_) => None,
        }
    }

    /// The block under `key`, if it is a block.
    #[must_use]
    pub fn block(&self, key: &str) -> Option<&Block> {
        match self.get(key)? {
            Value::Block(block) => Some(block),
            Value::Text(_) => None,
        }
    }

    /// Every key and its value, in the order written.
    pub fn entries(&self) -> impl Iterator<Item = (&str, &Value)> {
        self.0.iter().map(|(name, value)| (name.as_str(), value))
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Token {
    Open,
    Close,
    Text(String),
}

/// Reads `KeyValues` text leniently (05 §3): quoted strings with the escapes `\n`, `\t`, `\\`
/// and `\"`, any other escaped character standing for itself; bare words; braces; `//`
/// comments to the end of the line. Broken input gives whatever parsed before the break.
#[must_use]
pub fn parse(text: &str) -> Block {
    let tokens = tokenize(text);
    let mut tokens = tokens.into_iter().peekable();
    parse_block(&mut tokens)
}

fn parse_block(tokens: &mut std::iter::Peekable<std::vec::IntoIter<Token>>) -> Block {
    let mut block = Block::default();
    while let Some(token) = tokens.next() {
        let Token::Text(key) = token else {
            if token == Token::Close {
                break;
            }
            continue;
        };
        match tokens.peek() {
            Some(Token::Open) => {
                tokens.next();
                let inner = parse_block(tokens);
                block.0.push((key, Value::Block(inner)));
            }
            Some(Token::Text(_)) => {
                if let Some(Token::Text(value)) = tokens.next() {
                    block.0.push((key, Value::Text(value)));
                }
            }
            Some(Token::Close) | None => {}
        }
    }
    block
}

fn tokenize(text: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            c if c.is_whitespace() => {}
            '/' if chars.peek() == Some(&'/') => {
                for c in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
            }
            '{' => tokens.push(Token::Open),
            '}' => tokens.push(Token::Close),
            '"' => {
                let mut value = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => match chars.next() {
                            Some('n') => value.push('\n'),
                            Some('t') => value.push('\t'),
                            Some(other) => value.push(other),
                            None => value.push('\\'),
                        },
                        c => value.push(c),
                    }
                }
                tokens.push(Token::Text(value));
            }
            c => {
                let mut value = String::from(c);
                while let Some(&next) = chars.peek() {
                    if next.is_whitespace() || matches!(next, '{' | '}' | '"') {
                        break;
                    }
                    value.push(next);
                    chars.next();
                }
                tokens.push(Token::Text(value));
            }
        }
    }
    tokens
}

/// CS2's app id.
const CS2_APP_ID: &str = "730";

/// The folder name when a manifest gives none (05 §3).
pub const DEFAULT_INSTALL_DIR: &str = "Counter-Strike Global Offensive";

/// The Steam libraries to look for CS2 in, in order (05 §3): those whose `apps` lists 730,
/// then Steam's own folder, then the rest. Only numeric keys of `libraryfolders` count; an
/// entry is a block with `path`, or a bare path as older Steam clients wrote it. A library
/// is listed once, compared without regard to case or the kind of slash. Without the file,
/// Steam's folder is the only library.
#[must_use]
pub fn libraries(steam_dir: &str, libraryfolders: Option<&str>) -> Vec<String> {
    let mut with_cs2 = Vec::new();
    let mut others = vec![steam_dir.to_owned()];
    let root = libraryfolders.map(parse);
    let entries = root
        .as_ref()
        .and_then(|root| root.block("libraryfolders"))
        .into_iter()
        .flat_map(Block::entries)
        .filter(|(key, _)| !key.is_empty() && key.bytes().all(|byte| byte.is_ascii_digit()));
    for (_, entry) in entries {
        match entry {
            Value::Text(path) => others.push(path.clone()),
            Value::Block(library) => {
                let Some(path) = library.text("path").filter(|path| !path.is_empty()) else {
                    continue;
                };
                let lists_cs2 = library
                    .block("apps")
                    .is_some_and(|apps| apps.get(CS2_APP_ID).is_some());
                if lists_cs2 {
                    with_cs2.push(path.to_owned());
                } else {
                    others.push(path.to_owned());
                }
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    with_cs2
        .into_iter()
        .chain(others)
        .filter(|path| seen.insert(same_place(path)))
        .collect()
}

/// A path as compared for sameness: Windows' slashes, no trailing one, any case.
fn same_place(path: &str) -> String {
    path.replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}

/// The folder an app manifest names, `AppState` → `installdir`, or
/// [`DEFAULT_INSTALL_DIR`] (05 §3).
#[must_use]
pub fn install_dir(manifest: &str) -> String {
    parse(manifest)
        .block("AppState")
        .and_then(|state| state.text("installdir"))
        .filter(|dir| !dir.is_empty())
        .unwrap_or(DEFAULT_INSTALL_DIR)
        .to_owned()
}

/// The account Steam last signed in with on this computer, from its `config/loginusers.vdf`
/// (02 SI-7): the file's one account; of several, the one marked `MostRecent` "1"; else the
/// one with the latest `Timestamp`; else none. Only keys of 17 digits that parse as a
/// Steam account id count.
#[must_use]
pub fn last_account(loginusers: &str) -> Option<SteamId64> {
    let root = parse(loginusers);
    let accounts: Vec<(SteamId64, &Block)> = root
        .block("users")?
        .entries()
        .filter_map(|(key, value)| match value {
            Value::Block(block) => SteamId64::parse(key).map(|id| (id, block)),
            Value::Text(_) => None,
        })
        .collect();
    if let [(id, _)] = accounts.as_slice() {
        return Some(*id);
    }
    let recent: Vec<SteamId64> = accounts
        .iter()
        .filter(|(_, block)| block.text("MostRecent") == Some("1"))
        .map(|(id, _)| *id)
        .collect();
    if let [id] = recent.as_slice() {
        return Some(*id);
    }
    let stamped: Vec<(u64, SteamId64)> = accounts
        .iter()
        .filter_map(|(id, block)| Some((block.text("Timestamp")?.parse().ok()?, *id)))
        .collect();
    let latest = stamped.iter().map(|(at, _)| *at).max()?;
    match stamped
        .iter()
        .filter(|(at, _)| *at == latest)
        .collect::<Vec<_>>()
        .as_slice()
    {
        [(_, id)] => Some(*id),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
