use std::env;
use std::net::SocketAddr;

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub addr: SocketAddr,
    pub db_path: String,
    pub static_dir: String,
    pub admin_password: String,
    pub jwt_secret: String,
    pub log_level: String,
}

impl ServerConfig {
    pub fn from_env() -> Self {
        let port: u16 = env::var("ANTEUP_PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse()
            .expect("ANTEUP_PORT must be a valid port number");

        Self {
            addr: SocketAddr::from(([0, 0, 0, 0], port)),
            db_path: env::var("ANTEUP_DB_PATH").unwrap_or_else(|_| "anteup.db".to_string()),
            static_dir: env::var("ANTEUP_STATIC_DIR").unwrap_or_else(|_| "gui/dist".to_string()),
            admin_password: env::var("ANTEUP_ADMIN_PASSWORD")
                .unwrap_or_else(|_| "changeme".to_string()),
            jwt_secret: env::var("ANTEUP_JWT_SECRET")
                .unwrap_or_else(|_| uuid::Uuid::new_v4().to_string()),
            log_level: env::var("ANTEUP_LOG_LEVEL").unwrap_or_else(|_| "info".to_string()),
        }
    }
}
