use laravel::config::Section;

/// The API keys that providers fall back to. A key saved on the AI settings page wins.
#[derive(Clone, Section)]
pub struct Ai {
    #[env("ANTHROPIC_API_KEY")]
    pub anthropic: Option<String>,

    #[env("OPENROUTER_API_KEY")]
    pub openrouter: Option<String>,

    #[env("OPENAI_API_KEY")]
    pub openai: Option<String>,

    #[env("GEMINI_API_KEY")]
    pub gemini: Option<String>,

    #[env("ELEVENLABS_API_KEY")]
    pub eleven: Option<String>,
}

impl Ai {
    /// The keys that are actually set, by provider.
    pub fn keys(&self) -> Vec<(&'static str, String)> {
        [
            ("anthropic", &self.anthropic),
            ("openrouter", &self.openrouter),
            ("openai", &self.openai),
            ("gemini", &self.gemini),
            ("eleven", &self.eleven),
        ]
        .into_iter()
        .filter_map(|(provider, key)| {
            key.as_ref()
                .filter(|key| !key.trim().is_empty())
                .map(|key| (provider, key.clone()))
        })
        .collect()
    }
}
