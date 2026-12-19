use std::time::Duration;

use ostrakon_domain::Interval;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

const TIMEOUT: Duration = Duration::from_secs(10);

/// What the server needs to sell Partner. The products are Polar product ids, one per interval.
#[derive(Clone)]
pub struct PolarConfig {
    /// `https://api.polar.sh`, or `https://sandbox-api.polar.sh` while testing.
    pub api: String,
    pub token: String,
    pub monthly_product: String,
    pub yearly_product: String,
    pub webhook_secret: String,
}

impl std::fmt::Debug for PolarConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "PolarConfig({})", self.api)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum PolarError {
    #[error("Polar could not be reached: {0}")]
    Network(#[from] reqwest::Error),
    #[error("Polar answered with status {0}")]
    Status(u16),
}

#[derive(Debug, Clone)]
pub struct Polar {
    config: PolarConfig,
    http: reqwest::Client,
}

#[derive(Deserialize)]
struct Checkout {
    url: String,
}

#[derive(Deserialize)]
struct CustomerSession {
    customer_portal_url: String,
}

impl Polar {
    pub fn new(config: PolarConfig) -> Result<Self, PolarError> {
        Ok(Self { config, http: reqwest::Client::builder().timeout(TIMEOUT).build()? })
    }

    #[must_use]
    pub fn webhook_secret(&self) -> &str {
        &self.config.webhook_secret
    }

    /// A checkout page for Partner. The account id travels as the external customer id and in the
    /// metadata, so every webhook names the account it is for.
    pub async fn checkout(
        &self,
        account: Uuid,
        email: &str,
        interval: Interval,
        success_url: &str,
    ) -> Result<String, PolarError> {
        let product = match interval {
            Interval::Month => &self.config.monthly_product,
            Interval::Year => &self.config.yearly_product,
        };
        let body = json!({
            "products": [product],
            "customer_email": email,
            "external_customer_id": account.to_string(),
            "success_url": success_url,
            "metadata": { "account_id": account.to_string() },
        });
        let checkout: Checkout = self.post("/v1/checkouts/", &body).await?;
        Ok(checkout.url)
    }

    /// A link into Polar's customer portal, where the account holder cancels or changes card.
    pub async fn portal(&self, account: Uuid) -> Result<String, PolarError> {
        let body = json!({ "external_customer_id": account.to_string() });
        let session: CustomerSession = self.post("/v1/customer-sessions/", &body).await?;
        Ok(session.customer_portal_url)
    }

    async fn post<T: for<'de> Deserialize<'de>>(&self, path: &str, body: &serde_json::Value) -> Result<T, PolarError> {
        let response = self
            .http
            .post(format!("{}{path}", self.config.api))
            .bearer_auth(&self.config.token)
            .json(body)
            .send()
            .await?;
        if !response.status().is_success() {
            return Err(PolarError::Status(response.status().as_u16()));
        }
        Ok(response.json().await?)
    }
}

#[cfg(test)]
mod tests {
    use axum::routing::post;
    use axum::{Json, Router};

    use super::*;

    /// Polar's API stands in as a local server that checks what it is sent.
    #[tokio::test]
    async fn sends_the_account_and_reads_the_links() {
        let api = Router::new()
            .route(
                "/v1/checkouts/",
                post(|Json(b): Json<serde_json::Value>| async move {
                    assert_eq!(b["products"][0], "prod_year");
                    assert_eq!(b["external_customer_id"], b["metadata"]["account_id"]);
                    Json(json!({ "url": "https://polar.test/checkout/1" }))
                }),
            )
            .route(
                "/v1/customer-sessions/",
                post(|| async { Json(json!({ "customer_portal_url": "https://polar.test/portal" })) }),
            );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, api).await });
        let polar = Polar::new(PolarConfig {
            api: format!("http://{addr}"),
            token: "polar_oat_test".into(),
            monthly_product: "prod_month".into(),
            yearly_product: "prod_year".into(),
            webhook_secret: "whs".into(),
        })
        .unwrap();
        let account = Uuid::now_v7();
        assert_eq!(
            polar.checkout(account, "a@b.com", Interval::Year, "https://site/ok").await.unwrap(),
            "https://polar.test/checkout/1"
        );
        assert_eq!(polar.portal(account).await.unwrap(), "https://polar.test/portal");
    }
}
