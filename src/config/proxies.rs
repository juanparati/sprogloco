use laravel::config::Section;

/// The proxies whose `X-Forwarded-*` headers to believe, such as the one terminating HTTPS in
/// front of the container: addresses, networks like `172.16.0.0/12`, or `*` for whichever calls.
#[derive(Clone, Section)]
pub struct Proxies {
    #[env("TRUSTED_PROXIES", separator = ",")]
    pub trusted: Vec<String>,
}
