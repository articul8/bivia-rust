use crate::client::Client;
use crate::error;
use crate::types::{Health, Readiness};

/// Resource for service health and readiness endpoints.
pub struct ServiceResource<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> ServiceResource<'a> {
    /// `GET /health` -- Check service health, readiness, model version, and capabilities.
    pub async fn health(&self) -> error::Result<Health> {
        self.client.get("/health").await
    }

    /// `GET /ready` -- Check whether the service is ready to serve decisions.
    pub async fn ready(&self) -> error::Result<Readiness> {
        self.client.get("/ready").await
    }
}
