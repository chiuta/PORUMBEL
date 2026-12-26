//! `porumbel check-update`: asks GitHub, only when you type it, whether a newer PORUMBEL exists.
//! It is read-only: the list of releases is read with the system `curl` (PORUMBEL has no TLS code
//! and no third-party crates), the version numbers are compared and the answer is printed.
//! Nothing is downloaded or installed, and PORUMBEL never does this by itself.

use std::cmp::Ordering;
use std::process::Command;

/// The only host the command contacts; it sees the user's IP address.
pub const HOST: &str = "api.github.com";
/// Where the user gets a newer version from, by hand.
pub const RELEASES_PAGE: &str = "https://github.com/chiuta/PORUMBEL/releases";
const RELEASES_URL: &str = "https://api.github.com/repos/chiuta/PORUMBEL/releases?per_page=20";
const TAGS_URL: &str = "https://api.github.com/repos/chiuta/PORUMBEL/tags?per_page=30";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// No published version is newer than this one.
    Newest,
    /// A newer version exists (written without the leading `v`).
    Newer(String),
}

/// The command: say who is contacted, ask, print the answer. Returns the exit code.
pub fn run(current: &str) -> i32 {
    eprintln!("porumbel: asking {HOST} for the newest version (GitHub sees your IP address)…");
    match check(current, curl_get) {
        Ok(Outcome::Newest) => println!("You have the newest version ({current})."),
        Ok(Outcome::Newer(v)) => println!("Version {v} is available: {RELEASES_PAGE}"),
        Err(e) => {
            eprintln!("porumbel: cannot check for a new version: {e}");
            return 1;
        }
    }
    0
}

/// Compare `current` with what GitHub publishes; `get` fetches an address (status, body).
fn check(
    current: &str,
    get: impl Fn(&str) -> Result<(u16, String), String>,
) -> Result<Outcome, String> {
    let mine = parse_version(current).ok_or("this build has no version number")?;
    let ask = |url: &str, field: &str| -> Result<Option<(Version, String)>, String> {
        let (status, body) = get(url)?;
        match status {
            200 => newest(&body, field),
            403 | 429 => Err(format!(
                "{HOST} refused the request (HTTP {status}), usually its limit of 60 requests an \
                 hour from one address; try again later"
            )),
            _ => Err(format!("{HOST} answered HTTP {status}")),
        }
    };
    // a project without releases still has its version tags
    let found = match ask(RELEASES_URL, "tag_name")? {
        Some(f) => Some(f),
        None => ask(TAGS_URL, "name")?,
    };
    let (version, name) =
        found.ok_or_else(|| format!("no published version was found on {HOST}"))?;
    Ok(if version > mine {
        Outcome::Newer(name)
    } else {
        Outcome::Newest
    })
}

/// The highest version in a GitHub reply: releases (`field` = `tag_name`; drafts skipped,
/// pre-releases kept) or tags (`name`). Names that are not versions are ignored.
fn newest(body: &str, field: &str) -> Result<Option<(Version, String)>, String> {
    let Some(Json::Arr(items)) = parse_json(body) else {
        return Err(format!("{HOST} sent a reply that is not a list"));
    };
    Ok(items
        .iter()
        .filter(|i| !matches!(i.get("draft"), Some(Json::Bool(true))))
        .filter_map(|i| match i.get(field) {
            Some(Json::Str(tag)) => Some((
                parse_version(tag)?,
                tag.strip_prefix('v').unwrap_or(tag).to_string(),
            )),
            _ => None,
        })
        .max_by(|a, b| a.0.cmp(&b.0)))
}

/// One dot-separated part of a pre-release label. The order of the variants is the SemVer rule:
/// numbers come before words, and numbers compare as numbers (`alpha.10` > `alpha.9`).
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Pre {
    Num(u64),
    Word(String),
}

#[derive(Debug, PartialEq, Eq)]
struct Version {
    /// `1.2.0` is kept as `[1, 2]`, so that it equals `1.2`.
    core: Vec<u64>,
    pre: Vec<Pre>,
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.core
            .cmp(&other.core)
            .then_with(|| match (self.pre.is_empty(), other.pre.is_empty()) {
                // the final release is newer than any of its pre-releases
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                _ => self.pre.cmp(&other.pre),
            })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn number(s: &str) -> Option<u64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

/// `v1.2.3`, `1.2.3-rc.4`, `0.2.0-alpha.10+build` → a comparable version; anything else
/// (`engine-v1.0`, `nightly`) → `None`.
fn parse_version(tag: &str) -> Option<Version> {
    let t = tag.strip_prefix('v').unwrap_or(tag);
    let t = t.split('+').next()?;
    let (core, pre) = match t.split_once('-') {
        Some((core, pre)) => (core, Some(pre)),
        None => (t, None),
    };
    let mut core = core.split('.').map(number).collect::<Option<Vec<_>>>()?;
    while core.len() > 1 && core.last() == Some(&0) {
        core.pop();
    }
    let pre = match pre {
        None => Vec::new(),
        Some(p) => p
            .split('.')
            .map(|part| match number(part) {
                Some(n) => Some(Pre::Num(n)),
                None if part.is_empty() => None,
                None => Some(Pre::Word(part.to_string())),
            })
            .collect::<Option<Vec<_>>>()?,
    };
    Some(Version { core, pre })
}

/// Just enough JSON to read GitHub's lists; numbers are read and thrown away.
#[derive(Debug)]
enum Json {
    Null,
    Bool(bool),
    Num,
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
}

/// The whole text as one JSON value, or `None`.
fn parse_json(text: &str) -> Option<Json> {
    let mut r = Reader {
        b: text.as_bytes(),
        i: 0,
    };
    let v = r.value(0)?;
    r.space();
    (r.i == r.b.len()).then_some(v)
}

struct Reader<'a> {
    b: &'a [u8],
    i: usize,
}

impl Reader<'_> {
    fn space(&mut self) {
        while self.b.get(self.i).is_some_and(u8::is_ascii_whitespace) {
            self.i += 1;
        }
    }

    fn eat(&mut self, c: u8) -> bool {
        self.space();
        let found = self.b.get(self.i) == Some(&c);
        if found {
            self.i += 1;
        }
        found
    }

    fn value(&mut self, depth: u32) -> Option<Json> {
        if depth > 32 {
            return None;
        }
        self.space();
        match *self.b.get(self.i)? {
            b'"' => self.string().map(Json::Str),
            b'[' => {
                self.i += 1;
                let mut items = Vec::new();
                while !self.eat(b']') {
                    if !items.is_empty() && !self.eat(b',') {
                        return None;
                    }
                    items.push(self.value(depth + 1)?);
                }
                Some(Json::Arr(items))
            }
            b'{' => {
                self.i += 1;
                let mut fields = Vec::new();
                while !self.eat(b'}') {
                    if !fields.is_empty() && !self.eat(b',') {
                        return None;
                    }
                    self.space();
                    let key = self.string()?;
                    if !self.eat(b':') {
                        return None;
                    }
                    fields.push((key, self.value(depth + 1)?));
                }
                Some(Json::Obj(fields))
            }
            _ => self.word(),
        }
    }

    /// `true`, `false`, `null` or a number.
    fn word(&mut self) -> Option<Json> {
        let start = self.i;
        while self
            .b
            .get(self.i)
            .is_some_and(|c| c.is_ascii_alphanumeric() || b"+-.".contains(c))
        {
            self.i += 1;
        }
        match std::str::from_utf8(&self.b[start..self.i]).ok()? {
            "true" => Some(Json::Bool(true)),
            "false" => Some(Json::Bool(false)),
            "null" => Some(Json::Null),
            n => n.parse::<f64>().ok().map(|_| Json::Num),
        }
    }

    fn string(&mut self) -> Option<String> {
        if self.b.get(self.i) != Some(&b'"') {
            return None;
        }
        self.i += 1;
        let mut out = Vec::new();
        loop {
            let c = *self.b.get(self.i)?;
            self.i += 1;
            match c {
                b'"' => return Some(String::from_utf8_lossy(&out).into_owned()),
                b'\\' => {
                    let e = *self.b.get(self.i)?;
                    self.i += 1;
                    match e {
                        b'"' | b'\\' | b'/' => out.push(e),
                        b'n' => out.push(b'\n'),
                        b't' => out.push(b'\t'),
                        b'r' => out.push(b'\r'),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'u' => {
                            let hex = std::str::from_utf8(self.b.get(self.i..self.i + 4)?).ok()?;
                            let code = u32::from_str_radix(hex, 16).ok()?;
                            self.i += 4;
                            // half of a surrogate pair becomes U+FFFD: no version name has one
                            let ch = char::from_u32(code).unwrap_or('\u{FFFD}');
                            out.extend_from_slice(ch.encode_utf8(&mut [0; 4]).as_bytes());
                        }
                        _ => return None,
                    }
                }
                _ => out.push(c),
            }
        }
    }
}

/// GET with the system `curl`: status and body.
fn curl_get(url: &str) -> Result<(u16, String), String> {
    let out = Command::new("curl")
        .args([
            "--silent",
            "--show-error",
            "--location",
            "--max-redirs",
            "3",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--connect-timeout",
            "15",
            "--max-time",
            "60",
            "--user-agent",
            "PORUMBEL",
            "--header",
            "Accept: application/vnd.github+json",
            "--write-out",
            "\n%{http_code}",
            "--url",
            url,
        ])
        .output()
        .map_err(|e| format!("cannot run curl ({e}); install curl or look at {RELEASES_PAGE}"))?;
    if !out.status.success() {
        return Err(format!(
            "cannot reach {HOST}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    split_reply(&String::from_utf8_lossy(&out.stdout))
}

/// `curl --write-out "\n%{http_code}"` output → (status, body).
fn split_reply(out: &str) -> Result<(u16, String), String> {
    out.rsplit_once('\n')
        .and_then(|(body, code)| Some((code.trim().parse().ok()?, body.to_string())))
        .ok_or_else(|| "curl gave no reply".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        parse_version(s).unwrap_or_else(|| panic!("not a version: {s}"))
    }

    #[test]
    fn versions_compare_like_semver() {
        let ascending = [
            "0.1.0-alpha.1",
            "0.2.0-alpha",
            "0.2.0-alpha.9",
            "0.2.0-alpha.10",
            "0.2.0-alpha.beta",
            "0.2.0-beta.1",
            "v0.2.0",
            "0.2.9",
            "0.3.0-rc.1",
            "0.3.0",
            "0.10.0",
            "1.0.0",
        ];
        for pair in ascending.windows(2) {
            assert!(v(pair[0]) < v(pair[1]), "{} < {}", pair[0], pair[1]);
        }
        assert_eq!(v("v1.2"), v("1.2.0"));
        assert_eq!(v("1.2.0+build.7"), v("1.2.0"));
        assert!(
            parse_version(env!("CARGO_PKG_VERSION")).is_some(),
            "own version"
        );
    }

    #[test]
    fn only_tags_that_look_like_versions_count() {
        for bad in [
            "engine-v1.2.0",
            "nightly",
            "",
            "v",
            "vv1.0",
            "1..2",
            "1.2.x",
            "1.0.0-",
            "-1.0",
        ] {
            assert!(parse_version(bad).is_none(), "{bad:?}");
        }
    }

    // shaped like the GitHub API reply, with what must be skipped
    const RELEASES: &str = r#"[
      {"tag_name":"v9.9.9","draft":true,"prerelease":false,"body":null},
      {"tag_name":"engine-v9.0.0","draft":false,"prerelease":false},
      {"tag_name":"v0.2.0-alpha.9","draft":false,"prerelease":true},
      {"tag_name":"v0.2.0-alpha.10","draft":false,"prerelease":true,
       "body":"Signed \"here\", \u0103 and \ud83d\udce6\n","id":1234567,
       "assets":[{"name":"x.zip","size":3}],"author":{"login":"chiuta","site_admin":false}}
    ]"#;

    /// A stand-in for GitHub: what the releases list and the tags list answer.
    fn server(
        releases: (u16, &'static str),
        tags: (u16, &'static str),
    ) -> impl Fn(&str) -> Result<(u16, String), String> {
        move |url| {
            let (status, body) = if url == RELEASES_URL {
                releases
            } else {
                assert_eq!(url, TAGS_URL);
                tags
            };
            Ok((status, body.to_string()))
        }
    }

    #[test]
    fn a_newer_pre_release_is_offered_and_drafts_are_not() {
        let s = server((200, RELEASES), (500, ""));
        assert_eq!(
            check("0.2.0-alpha.6", &s),
            Ok(Outcome::Newer("0.2.0-alpha.10".into()))
        );
        assert_eq!(check("0.2.0-alpha.10", &s), Ok(Outcome::Newest));
        assert_eq!(check("0.2.0", &s), Ok(Outcome::Newest));
    }

    #[test]
    fn without_releases_the_tags_are_read() {
        let tags = r#"[{"name":"v0.4.0"},{"name":"engine-v7"},{"name":"v0.5.0"}]"#;
        let s = server((200, "[]"), (200, tags));
        assert_eq!(check("0.4.0", &s), Ok(Outcome::Newer("0.5.0".into())));
        let none = server((200, "[]"), (200, "[]"));
        assert!(check("0.4.0", &none)
            .unwrap_err()
            .contains("no published version"));
    }

    #[test]
    fn errors_are_reported_not_guessed() {
        for (status, body, expected) in [
            (
                403,
                r#"{"message":"API rate limit exceeded"}"#,
                "60 requests",
            ),
            (500, "", "HTTP 500"),
            (200, r#"{"message":"Not Found"}"#, "not a list"),
            (200, "<html>", "not a list"),
            (200, r#"[{"tag_name":"v1.0.0""#, "not a list"),
        ] {
            let s = server((status, body), (status, body));
            let e = check("0.2.0", &s).unwrap_err();
            assert!(e.contains(expected), "{status}: {e}");
        }
        let offline = |_: &str| -> Result<(u16, String), String> { Err("cannot reach".into()) };
        assert_eq!(check("0.2.0", offline), Err("cannot reach".to_string()));
    }

    #[test]
    fn broken_or_absurdly_deep_json_is_refused() {
        for bad in [
            "",
            "[1,]",
            "[1 2]",
            "{\"a\"}",
            "{\"a\":1,}",
            "[\"x]",
            "[\"\\q\"]",
            "[] []",
        ] {
            assert!(parse_json(bad).is_none(), "{bad:?}");
        }
        let deep = "[".repeat(100_000) + &"]".repeat(100_000);
        assert!(parse_json(&deep).is_none());
    }

    #[test]
    fn the_status_is_the_last_line_of_curl_output() {
        assert_eq!(
            split_reply("[\n{}\n]\n200"),
            Ok((200, "[\n{}\n]".to_string()))
        );
        assert!(split_reply("").is_err());
        assert!(split_reply("body\nnot-a-number").is_err());
    }
}
