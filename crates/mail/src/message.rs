/// One mail, ready to send.
#[derive(Clone, PartialEq, Eq)]
pub struct Mail {
    pub to: String,
    pub subject: String,
    pub text: String,
}

impl std::fmt::Debug for Mail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // the body holds a secret link
        write!(f, "Mail({:?})", self.subject)
    }
}

impl Mail {
    #[must_use]
    pub fn confirm(to: &str, link: &str) -> Self {
        Self {
            to: to.to_owned(),
            subject: "Confirm your OstrakonDB email address".into(),
            text: format!(
                "Open this link to confirm your address and make your first API key:\n\n{link}\n\n\
                The link works for two days. If you did not sign up, ignore this mail and nothing happens.\n"
            ),
        }
    }

    #[must_use]
    pub fn reset(to: &str, link: &str) -> Self {
        Self {
            to: to.to_owned(),
            subject: "Reset your OstrakonDB password".into(),
            text: format!(
                "Open this link to choose a new password:\n\n{link}\n\n\
                The link works for one hour and signs you out everywhere else. If you did not ask for it, \
                ignore this mail: your password stays as it is.\n"
            ),
        }
    }
}
