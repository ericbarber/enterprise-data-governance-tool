use std::{env, net::IpAddr};

use anyhow::{Context, bail};

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub host: IpAddr,
    pub port: u16,
    pub database_url: String,
    pub database_max_connections: u32,
    pub cors_allowed_origin: Option<String>,
    pub auth_mode: AuthMode,
    pub entra_tenant_id: Option<String>,
    pub entra_client_id: Option<String>,
    pub entra_issuer: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AuthMode {
    Development,
    Oidc,
}

impl AppConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            host: env_or("APP_HOST", "0.0.0.0")
                .parse()
                .context("APP_HOST must be a valid IP address")?,
            port: env_or("APP_PORT", "8080")
                .parse()
                .context("APP_PORT must be a valid TCP port")?,
            database_url: env_required("DATABASE_URL")?,
            database_max_connections: env_or("DATABASE_MAX_CONNECTIONS", "5")
                .parse()
                .context("DATABASE_MAX_CONNECTIONS must be a positive integer")?,
            cors_allowed_origin: env_optional("CORS_ALLOWED_ORIGIN"),
            auth_mode: match env_or("AUTH_MODE", "development").as_str() {
                "development" => AuthMode::Development,
                "oidc" => AuthMode::Oidc,
                other => bail!("AUTH_MODE must be development or oidc, got {other}"),
            },
            entra_tenant_id: env_optional("ENTRA_TENANT_ID"),
            entra_client_id: env_optional("ENTRA_CLIENT_ID"),
            entra_issuer: env_optional("ENTRA_ISSUER"),
        })
    }

    pub fn validate(&self) -> anyhow::Result<()> {
        if self.database_max_connections == 0 {
            bail!("DATABASE_MAX_CONNECTIONS must be greater than zero");
        }

        if self.auth_mode == AuthMode::Oidc {
            if self
                .entra_tenant_id
                .as_deref()
                .unwrap_or_default()
                .is_empty()
            {
                bail!("ENTRA_TENANT_ID is required when AUTH_MODE=oidc");
            }
            if self
                .entra_client_id
                .as_deref()
                .unwrap_or_default()
                .is_empty()
            {
                bail!("ENTRA_CLIENT_ID is required when AUTH_MODE=oidc");
            }
            if self.entra_issuer.as_deref().unwrap_or_default().is_empty() {
                bail!("ENTRA_ISSUER is required when AUTH_MODE=oidc");
            }
        }

        Ok(())
    }
}

fn env_required(key: &str) -> anyhow::Result<String> {
    env::var(key).with_context(|| format!("{key} is required"))
}

fn env_optional(key: &str) -> Option<String> {
    env::var(key).ok().filter(|value| !value.trim().is_empty())
}

fn env_or(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_owned())
}
