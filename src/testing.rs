use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("ANTHROPIC_API_KEY", ""),
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            // Tests run in parallel, so they wait for each other's writes instead of failing...
            (
                "DATABASE_URL",
                "sqlite://storage/app/testing.sqlite?mode=rwc&journal_mode=wal&busy_timeout=10000",
            ),
            ("ELEVENLABS_API_KEY", ""),
            ("FEATURE_STORE", "memory"),
            ("GEMINI_API_KEY", ""),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OPENAI_API_KEY", ""),
            ("OPENROUTER_API_KEY", ""),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
}
