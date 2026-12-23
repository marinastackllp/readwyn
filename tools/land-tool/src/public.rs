//! The text of a check as the public landing commit shows it.

use std::net::Ipv6Addr;
use std::sync::LazyLock;

use regex::{Captures, Regex};

const ADDRESS: &str = "<address>";
const HOST: &str = "<host>";

/// The ends of the names that only a private network knows.
const PRIVATE_ENDS: [&str; 6] = [".ts.net", ".local", ".internal", ".lan", ".home", ".arpa"];

fn pattern(text: &str) -> Regex {
    Regex::new(text).expect("a valid pattern")
}

/// A word that a limit of characters cut (`crate::journey`): a part of an address in it has
/// no form that the other patterns know.
static CUT: LazyLock<Regex> = LazyLock::new(|| pattern(r"\S+…"));
static INCUS_COMMAND: LazyLock<Regex> = LazyLock::new(|| {
    pattern(concat!(
        r"\b(incus (?:exec|list|info|start|stop|restart|launch|copy|delete",
        r"|(?:file|snapshot|config|image|storage|network) [a-z]+)) [^|;]+?",
        r"(: exit |: no end in | failed: | ended with |[;|)]|$)",
    ))
});
static INCUS_INSTANCE: LazyLock<Regex> = LazyLock::new(|| pattern(r"[\w.-]+:(readwyn-)"));
static URL_HOST: LazyLock<Regex> = LazyLock::new(|| pattern(r#"://([^\s/"'?#,;()<>|]+)"#));
static IPV6: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"\b[0-9A-Fa-f]{1,4}:[0-9A-Fa-f:.]*[0-9A-Fa-f]\b(?:%[\w.-]+)?"));
static IPV4: LazyLock<Regex> = LazyLock::new(|| pattern(r"\b\d{1,3}(?:\.\d{1,3}){3}\b(?::\d+)?"));
/// 8443 is the port of the API of Incus.
static INCUS_HOST: LazyLock<Regex> = LazyLock::new(|| pattern(r"[\w.-]+:8443\b"));
static NAMED_HOST: LazyLock<Regex> = LazyLock::new(|| {
    pattern(concat!(
        r#"(\blookup ["'`]?|\bresolve host(?:name)?:? ["'`]?"#,
        r#"|\bconnect to host |\bremote ["'`])([\w.-]*\w)"#,
    ))
});
static USER: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"[\w.+-]+@(?:\[?<address>\]?|[A-Za-z][\w.-]*)"));
static HOME: LazyLock<Regex> = LazyLock::new(|| {
    pattern(
        r#"((?:^|[^\w.~-])(?:-[A-Za-z]+)?)(?:/(?:home|Users)/|[A-Za-z]:\\Users\\)[^\s/\\"'`:,;()|]+"#,
    )
});

fn private(host: &str) -> bool {
    !host.contains('.') || PRIVATE_ENDS.iter().any(|end| host.ends_with(end))
}

/// `note` without the addresses, the private hosts, the users, and the home folders in it.
/// The name of a public host stays: it can be the cause of a failure.
pub(crate) fn note(note: &str) -> String {
    let text = CUT.replace_all(note, "…");
    let text = INCUS_COMMAND.replace_all(&text, "$1$2");
    let text = INCUS_INSTANCE.replace_all(&text, "$1");
    let text = URL_HOST.replace_all(&text, |found: &Captures| {
        let host = found[1].rsplit('@').next().unwrap_or_default();
        if host.contains(':') || private(host) {
            format!("://{ADDRESS}")
        } else {
            format!("://{host}")
        }
    });
    let text = IPV6.replace_all(&text, |found: &Captures| {
        let address = found[0].split('%').next().unwrap_or_default();
        // A path of Rust can have the form of an address: `cafe::bad`.
        let digit = address.contains(|c: char| c.is_ascii_digit());
        if digit && address.parse::<Ipv6Addr>().is_ok() {
            ADDRESS.to_owned()
        } else {
            found[0].to_owned()
        }
    });
    let text = IPV4.replace_all(&text, ADDRESS);
    let text = INCUS_HOST.replace_all(&text, ADDRESS);
    let text = NAMED_HOST.replace_all(&text, |found: &Captures| {
        let host = if private(&found[2]) { HOST } else { &found[2] };
        format!("{}{host}", &found[1])
    });
    let text = USER.replace_all(&text, "<user>");
    HOME.replace_all(&text, "${1}~").into_owned()
}
