//! Testlerin uygulaması (`#[laravel::test]` bunu çağırır). Site durumsuz: veritabanı yok.
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure().for_testing(env!("CARGO_MANIFEST_DIR")).with_envs([
        ("APP_ENV", "testing"),
        ("APP_DEBUG", "true"),
        ("CACHE_STORE", "memory"),
        ("SESSION_DRIVER", "memory"),
        ("OTEL_SDK_DISABLED", "true"),
    ])
}
