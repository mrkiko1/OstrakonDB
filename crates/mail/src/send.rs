use std::path::PathBuf;
use std::time::Duration;

use serde_json::json;

use crate::Mail;

const RESEND: &str = "https://api.resend.com/emails";
const TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, thiserror::Error)]
pub enum MailError {
    #[error("the mail service could not be reached: {0}")]
    Network(#[from] reqwest::Error),
    #[error("the mail service refused the mail with status {0}")]
    Refused(u16),
    #[error("the mail folder could not be written: {0}")]
    Folder(#[from] std::io::Error),
}

/// Where mail goes.
#[derive(Clone)]
pub enum Mailer {
    Resend {
        client: reqwest::Client,
        api_key: String,
        from: String,
    },
    /// Development: every mail becomes a file in this folder.
    Folder(PathBuf),
}

impl std::fmt::Debug for Mailer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Resend { from, .. } => write!(f, "Mailer::Resend({from})"),
            Self::Folder(dir) => write!(f, "Mailer::Folder({})", dir.display()),
        }
    }
}

impl Mailer {
    pub fn resend(api_key: String, from: String) -> Result<Self, MailError> {
        let client = reqwest::Client::builder().timeout(TIMEOUT).build()?;
        Ok(Self::Resend { client, api_key, from })
    }

    /// Sends a mail once. `idempotency_key` makes a retry of the same mail a no-op at Resend.
    pub async fn send(&self, mail: &Mail, idempotency_key: &str) -> Result<(), MailError> {
        match self {
            Self::Resend { client, api_key, from } => {
                let response = client
                    .post(RESEND)
                    .bearer_auth(api_key)
                    .header("Idempotency-Key", idempotency_key)
                    .json(&json!({ "from": from, "to": [mail.to], "subject": mail.subject, "text": mail.text }))
                    .send()
                    .await?;
                if !response.status().is_success() {
                    return Err(MailError::Refused(response.status().as_u16()));
                }
                tracing::info!(subject = %mail.subject, "mail sent");
                Ok(())
            }
            Self::Folder(dir) => {
                tokio::fs::create_dir_all(dir).await?;
                let name: String = idempotency_key.chars().filter(char::is_ascii_alphanumeric).collect();
                let body = format!("To: {}\nSubject: {}\n\n{}", mail.to, mail.subject, mail.text);
                tokio::fs::write(dir.join(format!("{name}.eml")), body).await?;
                tracing::info!(subject = %mail.subject, folder = %dir.display(), "mail written");
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn folder_mail_lands_in_a_file() {
        let dir = std::env::temp_dir().join(format!("ostrakon-mail-{}", std::process::id()));
        Mailer::Folder(dir.clone()).send(&Mail::confirm("a@b.com", "https://x/confirm#t"), "confirm-1").await.unwrap();
        let written = tokio::fs::read_to_string(dir.join("confirm1.eml")).await.unwrap();
        assert!(written.contains("To: a@b.com") && written.contains("https://x/confirm#t"));
        assert_eq!(format!("{:?}", Mail::reset("a@b.com", "secret")), "Mail(\"Reset your OstrakonDB password\")");
        tokio::fs::remove_dir_all(dir).await.unwrap();
    }
}
