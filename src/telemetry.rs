use tracing_subscriber::EnvFilter;

/// Structured JSON logs on Vercel, readable logs locally.
pub fn init() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let logs = tracing_subscriber::fmt().with_env_filter(filter);
    if std::env::var_os("VERCEL").is_some() {
        logs.json().init();
    } else {
        logs.init();
    }
}
