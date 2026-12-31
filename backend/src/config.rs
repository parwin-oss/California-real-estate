use std::{
    env,
    net::{IpAddr, SocketAddr},
    path::PathBuf,
};

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("DATABASE_URL environment variable is required")]
    MissingDatabaseUrl,

    #[error("Invalid APP_PORT or PORT environment variable")]
    InvalidPort,

    #[error("Invalid APP_HOST or HOST environment variable")]
    InvalidHost,

    #[error("Invalid SEED_DEMO environment variable")]
    InvalidSeedDemo,

    #[error("Invalid COOKIE_SECURE environment variable")]
    InvalidCookieSecure,

    #[error("Invalid CORS_ALLOWED_ORIGINS environment variable")]
    InvalidAllowedOrigins,

    #[error("Invalid PUBLIC_BASE_URL environment variable")]
    InvalidPublicBaseUrl,

    #[error("SMTP settings are incomplete or invalid")]
    InvalidSmtpConfiguration,

    #[error("Invalid database pool configuration")]
    InvalidDatabasePoolConfiguration,

    #[error("Invalid TRUST_PROXY_HEADERS environment variable")]
    InvalidTrustProxyHeaders,

    #[error("UPLOAD_DIR must be a non-empty path")]
    InvalidUploadDirectory,
}

pub struct Config {
    pub database_url: String,
    pub bind_addr: SocketAddr,
    pub upload_dir: PathBuf,
    pub seed_demo: bool,
    pub cookie_secure: bool,
    pub allowed_origins: Vec<String>,
    pub public_base_url: String,
    pub smtp: Option<SmtpConfig>,
    pub db_max_connections: u32,
    pub db_acquire_timeout_seconds: u64,
    pub trust_proxy_headers: bool,
}

pub struct SmtpConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub from: String,
    pub recipient: String,
}

impl std::fmt::Debug for SmtpConfig {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SmtpConfig")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("username", &"[REDACTED]")
            .field("password", &"[REDACTED]")
            .field("from", &self.from)
            .field("recipient", &self.recipient)
            .finish()
    }
}

impl std::fmt::Debug for Config {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Config")
            .field("database_url", &"[REDACTED]")
            .field("bind_addr", &self.bind_addr)
            .field("seed_demo", &self.seed_demo)
            .field("cookie_secure", &self.cookie_secure)
            .field("allowed_origins", &self.allowed_origins)
            .field("smtp", &self.smtp.as_ref().map(|_| "configured"))
            .finish()
    }
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let database_url = env::var("DATABASE_URL").map_err(|_| ConfigError::MissingDatabaseUrl)?;

        if database_url.trim().is_empty() {
            return Err(ConfigError::MissingDatabaseUrl);
        }

        let leptos_site_addr = env::var("LEPTOS_SITE_ADDR")
            .unwrap_or_else(|_| "0.0.0.0:3000".to_owned())
            .parse::<SocketAddr>()
            .map_err(|_| ConfigError::InvalidHost)?;
        let host = env::var("APP_HOST")
            .or_else(|_| env::var("HOST"))
            .unwrap_or_else(|_| leptos_site_addr.ip().to_string());

        let host: IpAddr = host.parse().map_err(|_| ConfigError::InvalidHost)?;

        let port = env::var("APP_PORT")
            .or_else(|_| env::var("PORT"))
            .unwrap_or_else(|_| leptos_site_addr.port().to_string())
            .parse::<u16>()
            .map_err(|_| ConfigError::InvalidPort)?;
        let upload_dir = env::var("UPLOAD_DIR")
            .unwrap_or_else(|_| "uploads".to_owned())
            .trim()
            .to_owned();
        if upload_dir.is_empty() {
            return Err(ConfigError::InvalidUploadDirectory);
        }

        let seed_demo =
            parse_bool_env("SEED_DEMO", false).map_err(|_| ConfigError::InvalidSeedDemo)?;

        let configured_cookie_secure =
            parse_bool_env("COOKIE_SECURE", false).map_err(|_| ConfigError::InvalidCookieSecure)?;

        let mut allowed_origins = env::var("CORS_ALLOWED_ORIGINS")
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|origin| !origin.is_empty())
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let public_base_url = env::var("PUBLIC_BASE_URL")
            .unwrap_or_else(|_| "http://localhost:3000".to_owned())
            .trim_end_matches('/')
            .to_owned();

        if !(public_base_url.starts_with("https://") || public_base_url.starts_with("http://"))
            || public_base_url.chars().any(char::is_whitespace)
            || public_base_url
                .chars()
                .any(|character| matches!(character, '?' | '#'))
        {
            return Err(ConfigError::InvalidPublicBaseUrl);
        }

        let public_uri = public_base_url
            .parse::<axum::http::Uri>()
            .map_err(|_| ConfigError::InvalidPublicBaseUrl)?;
        let public_origin = format!(
            "{}://{}",
            public_uri
                .scheme_str()
                .ok_or(ConfigError::InvalidPublicBaseUrl)?,
            public_uri
                .authority()
                .ok_or(ConfigError::InvalidPublicBaseUrl)?
        );
        if !allowed_origins
            .iter()
            .any(|origin| origin == &public_origin)
        {
            allowed_origins.push(public_origin);
        }
        if !configured_cookie_secure && public_uri.scheme_str() == Some("http") {
            let authority = public_uri
                .authority()
                .ok_or(ConfigError::InvalidPublicBaseUrl)?;
            let host = authority.host();
            if matches!(host, "localhost" | "127.0.0.1" | "0.0.0.0") {
                let port = authority.port_u16().unwrap_or(80);
                for local_host in ["localhost", "127.0.0.1", "0.0.0.0"] {
                    let origin = format!("http://{local_host}:{port}");
                    if !allowed_origins.iter().any(|allowed| allowed == &origin) {
                        allowed_origins.push(origin);
                    }
                }
            }
        }
        let cookie_secure = configured_cookie_secure || public_base_url.starts_with("https://");

        if allowed_origins
            .iter()
            .any(|origin| !(origin.starts_with("https://") || origin.starts_with("http://")))
        {
            return Err(ConfigError::InvalidAllowedOrigins);
        }

        let smtp = smtp_config_from_env()?;
        let db_max_connections = env::var("DB_MAX_CONNECTIONS")
            .unwrap_or_else(|_| "10".to_owned())
            .parse::<u32>()
            .ok()
            .filter(|value| (1..=100).contains(value))
            .ok_or(ConfigError::InvalidDatabasePoolConfiguration)?;
        let db_acquire_timeout_seconds = env::var("DB_ACQUIRE_TIMEOUT_SECONDS")
            .unwrap_or_else(|_| "10".to_owned())
            .parse::<u64>()
            .ok()
            .filter(|value| (1..=120).contains(value))
            .ok_or(ConfigError::InvalidDatabasePoolConfiguration)?;
        let trust_proxy_headers = parse_bool_env("TRUST_PROXY_HEADERS", false)
            .map_err(|_| ConfigError::InvalidTrustProxyHeaders)?;

        Ok(Self {
            database_url,
            bind_addr: SocketAddr::new(host, port),
            upload_dir: PathBuf::from(upload_dir),
            seed_demo,
            cookie_secure,
            allowed_origins,
            public_base_url,
            smtp,
            db_max_connections,
            db_acquire_timeout_seconds,
            trust_proxy_headers,
        })
    }
}

fn smtp_config_from_env() -> Result<Option<SmtpConfig>, ConfigError> {
    let host = env::var("SMTP_HOST")
        .ok()
        .filter(|value| !value.trim().is_empty());
    let username = env::var("SMTP_USER")
        .or_else(|_| env::var("SMTP_USERNAME"))
        .ok()
        .filter(|value| !value.trim().is_empty());
    let password = env::var("SMTP_PASS")
        .or_else(|_| env::var("SMTP_PASSWORD"))
        .ok()
        .filter(|value| !value.is_empty());
    let from = env::var("SMTP_FROM")
        .ok()
        .filter(|value| !value.trim().is_empty());
    let recipient = [
        "SMTP_TO",
        "AGENT_NOTIFY_EMAIL",
        "CONTACT_EMAIL",
        "AGENT_CONTACT_EMAIL",
    ]
    .into_iter()
    .find_map(|key| env::var(key).ok().filter(|value| !value.trim().is_empty()));

    if host.is_none()
        && username.is_none()
        && password.is_none()
        && from.is_none()
        && recipient.is_none()
    {
        return Ok(None);
    }

    let host = host.ok_or(ConfigError::InvalidSmtpConfiguration)?;
    let username = username.ok_or(ConfigError::InvalidSmtpConfiguration)?;
    let password = password.ok_or(ConfigError::InvalidSmtpConfiguration)?;
    let from = from.ok_or(ConfigError::InvalidSmtpConfiguration)?;
    let recipient = recipient
        .ok_or(ConfigError::InvalidSmtpConfiguration)?
        .trim()
        .to_owned();
    let port = env::var("SMTP_PORT")
        .unwrap_or_else(|_| "587".to_owned())
        .parse::<u16>()
        .ok()
        .filter(|port| *port > 0)
        .ok_or(ConfigError::InvalidSmtpConfiguration)?;

    if host.chars().any(char::is_whitespace)
        || from.parse::<lettre::message::Mailbox>().is_err()
        || recipient.parse::<lettre::message::Mailbox>().is_err()
    {
        return Err(ConfigError::InvalidSmtpConfiguration);
    }

    Ok(Some(SmtpConfig {
        host,
        port,
        username,
        password,
        from,
        recipient,
    }))
}

fn parse_bool_env(key: &str, default: bool) -> Result<bool, ()> {
    match env::var(key) {
        Ok(value) => match value.trim().to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" => Ok(true),
            "false" | "0" | "no" => Ok(false),
            _ => Err(()),
        },
        Err(_) => Ok(default),
    }
}
