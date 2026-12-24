//! [`NamespaceShape`] — the parts of a namespace that rules look at.

use super::host::Host;

/// How a namespace ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Ending {
    /// Neither `#` nor `/`.
    Bare,
    /// `#`
    Hash,
    /// `/`
    Slash,
    /// `/#`
    SlashHash,
}

impl Ending {
    fn of(rest: &str) -> (&str, Self) {
        [
            ("/#", Self::SlashHash),
            ("#", Self::Hash),
            ("/", Self::Slash),
        ]
        .into_iter()
        .find_map(|(text, ending)| Some((rest.strip_suffix(text)?, ending)))
        .unwrap_or((rest, Self::Bare))
    }

    /// What a label calls this ending.
    pub(super) const fn word(self) -> &'static str {
        match self {
            Self::Bare => "bare",
            Self::Hash => "hash",
            Self::Slash => "slash",
            Self::SlashHash => "slash-hash",
        }
    }
}

/// A namespace IRI taken apart.
#[derive(Debug, Clone, Copy)]
pub(crate) struct NamespaceShape<'a> {
    pub(super) scheme: &'a str,
    /// Up to and including the `@`.
    userinfo: &'a str,
    /// The host with neither user info nor port; `None` without `//`.
    pub(super) host: Option<&'a str>,
    port: Option<&'a str>,
    /// What follows the authority (or the scheme), without the ending.
    body: &'a str,
    pub(super) ending: Ending,
}

impl<'a> NamespaceShape<'a> {
    pub(crate) fn of(namespace: &'a str) -> Self {
        let (scheme, rest) = namespace.split_once(':').unwrap_or(("", namespace));
        let Some(hierarchy) = rest.strip_prefix("//") else {
            let (body, ending) = Ending::of(rest);
            return Self {
                scheme,
                userinfo: "",
                host: None,
                port: None,
                body,
                ending,
            };
        };
        let end = hierarchy.find(['/', '?', '#']).unwrap_or(hierarchy.len());
        let (authority, rest) = hierarchy.split_at(end);
        let (userinfo, address) = authority.split_at(authority.rfind('@').map_or(0, |at| at + 1));
        let (host, port) = Self::split_port(address);
        let (body, ending) = Ending::of(rest);
        Self {
            scheme,
            userinfo,
            host: Some(host),
            port,
            body,
            ending,
        }
    }

    fn split_port(address: &str) -> (&str, Option<&str>) {
        match address.rsplit_once(':') {
            // The colons of an IPv6 address sit inside its brackets.
            Some((host, port)) if !port.contains(']') => (host, Some(port)),
            _ => (address, None),
        }
    }

    /// The host without a leading `www.`, and whether there was one.
    pub(super) fn host_without_www(&self) -> (Option<&'a str>, bool) {
        let bare = self.host.and_then(|host| {
            let (start, rest) = host.split_at_checked(4)?;
            (start.eq_ignore_ascii_case("www.") && rest.contains('.')).then_some(rest)
        });
        (bare.or(self.host), bare.is_some())
    }

    fn is_web(&self) -> bool {
        self.host.is_some() && matches!(self.scheme, "http" | "https")
    }

    /// Equal for two namespaces exactly when they are the same but for the
    /// differences of [`NamespaceDifference`](super::NamespaceDifference).
    pub(crate) fn family(&self) -> String {
        let scheme = if self.is_web() { "http" } else { self.scheme };
        let Some(host) = self.host_without_www().0 else {
            return format!("{scheme}:{}", self.body);
        };
        let colon = if self.port.is_some() { ":" } else { "" };
        format!(
            "{scheme}://{}{}{colon}{}{}",
            self.userinfo,
            host.to_lowercase(),
            self.port.unwrap_or_default(),
            self.body,
        )
    }

    /// The host, or the first part of an IRI without `//` (a URN's
    /// namespace identifier).
    pub(super) fn naming_host(&self) -> Option<Host<'a>> {
        match self.host {
            Some(host) => Some(Host::new(host, self.port)),
            None => self.parts().next().map(|name| Host::new(name, None)),
        }
    }

    /// The segments behind the host, left to right.
    pub(super) fn segments(&self) -> impl Iterator<Item = &'a str> {
        self.parts().skip(usize::from(self.host.is_none()))
    }

    fn parts(&self) -> impl Iterator<Item = &'a str> {
        let has_host = self.host.is_some();
        self.body
            .split(move |c| matches!(c, '/' | '?' | '#') || (c == ':' && !has_host))
            .filter(|part| !part.is_empty())
    }
}
