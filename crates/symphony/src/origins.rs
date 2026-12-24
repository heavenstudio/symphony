//! The HTTPS origins this machine's server is reached at through a proxy that ends TLS in front of
//! it (`tailscale serve`), as the machine folder's [`FILE`] names each whole
//! (apps/symphony-server/README.md, "Behind an HTTPS proxy"). The proxy speaks plain HTTP to the
//! server, so nothing in a request says its page was HTTPS but the browser's Origin: the server
//! takes one named here, and no header any program on this machine could write.

use std::path::Path;

/// The machine folder's file naming the origins.
pub const FILE: &str = "origins.toml";
/// What a refusal of the file says follows from it.
const REFUSING: &str = "no HTTPS origin is taken from it";

/// The origins the machine folder `machine` names in its [`FILE`]: none where it holds none.
///
/// # Errors
///
/// The file is a link, another account's, or another account may write it; it does not read; it
/// holds anything but `https`, a list of origins, each `https://`, a lowercase host and a port or
/// none with nothing after it. Said by its path and the rule, never a value.
pub fn read(machine: &Path) -> Result<Vec<String>, String> {
    let path = machine.join(FILE);
    let Some(text) = crate::notices::kept_text(&path, REFUSING)? else {
        return Ok(Vec::new());
    };
    parse(&text).map_err(|why| format!("{}: {why}", path.display()))
}

/// The origins `text`, a [`FILE`], names.
fn parse(text: &str) -> Result<Vec<String>, String> {
    const LIST: &str = "`https` is not a list of strings";
    let named: toml::Table = toml::from_str(text).map_err(|error| error.message().to_string())?;
    if named.keys().any(|key| key != "https") {
        return Err("it holds a key other than `https`".into());
    }
    (named.get("https").and_then(toml::Value::as_array))
        .ok_or(LIST)?
        .iter()
        .map(|origin| {
            let origin = origin.as_str().ok_or(LIST)?;
            if !origin.starts_with("https://") {
                return Err("an origin is not https://".into());
            }
            crate::signed_in::checked_origin(origin)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_origin_is_named_whole_and_more_than_one_may_be() {
        assert_eq!(
            parse("https = [\"https://mac.tail.ts.net\", \"https://mac.tail.ts.net:8765\"]"),
            Ok(vec![
                "https://mac.tail.ts.net".to_string(),
                "https://mac.tail.ts.net:8765".to_string()
            ])
        );
        assert_eq!(parse("https = []"), Ok(vec![]));
    }

    #[test]
    fn anything_but_a_list_of_https_origins_is_refused() {
        for text in [
            "",
            "https = \"https://mac.tail.ts.net\"",
            "https = [7]",
            "https = [\"http://mac.tail.ts.net\"]",
            "https = [\"mac.tail.ts.net\"]",
            "https = [\"https://mac.tail.ts.net/\"]",
            "https = [\"https://mac.tail.ts.net:443\"]",
            "https = [\"https://*.ts.net\"]",
            "https = [\"https://mac.tail.ts.net\", \"null\"]",
            "https = [\"https://mac.tail.ts.net\"]\nhttp = []",
            "https = [",
        ] {
            assert!(parse(text).is_err(), "{text}");
        }
    }

    #[test]
    fn a_folder_with_no_file_names_none_and_a_file_refused_is_said_by_its_path() {
        let machine = crate::test_tree::Tree::new();
        assert_eq!(read(&machine.path("")), Ok(vec![]));
        let path = machine.write(FILE, "https = 7");
        let why = read(&machine.path("")).unwrap_err();
        assert!(why.starts_with(&path.display().to_string()), "{why}");
    }
}
