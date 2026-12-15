use serde::{Deserialize, Serialize};

use crate::error::{DomainError, DomainResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewLead {
    pub name: String,
    pub email: String,
    pub phone: String,
    pub message: String,
    #[serde(default)]
    pub intent: Option<String>,
    #[serde(default)]
    pub listing_id: Option<i64>,

    /// Honeypot field used to detect automated spam.
    /// It must never be displayed as a normal form field.
    #[serde(default)]
    pub website: String,
    #[serde(default)]
    pub consent_given: bool,
    #[serde(default)]
    pub consent_text: String,
}

impl NewLead {
    pub fn is_spam(&self) -> bool {
        !self.website.trim().is_empty()
    }

    pub fn validated(mut self) -> DomainResult<Self> {
        self.name = self.name.trim().to_owned();
        self.email = self.email.trim().to_ascii_lowercase();
        self.phone = self.phone.trim().to_owned();
        self.message = self.message.trim().to_owned();
        self.website = self.website.trim().to_owned();
        self.intent = self
            .intent
            .map(|intent| intent.trim().to_ascii_lowercase())
            .filter(|intent| !intent.is_empty());

        if self.listing_id.is_some_and(|id| id <= 0) {
            return Err(DomainError::Validation(
                "Property reference is invalid".to_owned(),
            ));
        }

        if self.intent.as_deref().is_some_and(|intent| {
            !matches!(
                intent,
                "buy" | "sell" | "invest" | "other" | "both" | "browse"
            )
        }) {
            return Err(DomainError::Validation(
                "Inquiry intent is invalid".to_owned(),
            ));
        }

        if self.name.is_empty() {
            return Err(DomainError::Validation("Name is required".to_owned()));
        }

        if !self.consent_given || self.consent_text.trim().is_empty() {
            return Err(DomainError::Validation(
                "Consent is required to submit this inquiry".to_owned(),
            ));
        }

        if self.consent_text.chars().count() > 1000 {
            return Err(DomainError::Validation(
                "Consent notice is too long".to_owned(),
            ));
        }

        if self.name.chars().count() > 100 {
            return Err(DomainError::Validation(
                "Name must not exceed 100 characters".to_owned(),
            ));
        }

        if self.email.chars().count() > 254 {
            return Err(DomainError::Validation(
                "Email address must not exceed 254 characters".to_owned(),
            ));
        }

        if self.email.is_empty() && self.phone.is_empty() {
            return Err(DomainError::Validation(
                "An email address or phone number is required".to_owned(),
            ));
        }

        if !self.email.is_empty() && !Self::looks_like_email(&self.email) {
            return Err(DomainError::Validation(
                "A valid email address is required".to_owned(),
            ));
        }

        if self.phone.chars().count() > 30 {
            return Err(DomainError::Validation(
                "Phone number must not exceed 30 characters".to_owned(),
            ));
        }

        if self
            .name
            .chars()
            .chain(self.phone.chars())
            .chain(self.message.chars())
            .any(char::is_control)
        {
            return Err(DomainError::Validation(
                "Contact details must not contain control characters".to_owned(),
            ));
        }

        if self.message.chars().count() < 10 {
            return Err(DomainError::Validation(
                "Message must contain at least 10 characters".to_owned(),
            ));
        }

        if self.message.chars().count() > 3000 {
            return Err(DomainError::Validation(
                "Message must not exceed 3000 characters".to_owned(),
            ));
        }

        Ok(self)
    }

    fn looks_like_email(value: &str) -> bool {
        let Some((local, domain)) = value.split_once('@') else {
            return false;
        };

        !local.is_empty()
            && !domain.is_empty()
            && domain.contains('.')
            && !domain.starts_with('.')
            && !domain.ends_with('.')
            && !value.chars().any(char::is_whitespace)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_lead() -> NewLead {
        NewLead {
            name: " Jane Smith ".to_owned(),
            email: " JANE@example.com ".to_owned(),
            phone: " 555-123-4567 ".to_owned(),
            message: " I want to view this property. ".to_owned(),
            intent: None,
            website: String::new(),
            listing_id: None,
            consent_given: true,
            consent_text: "Consent text".to_owned(),
        }
    }

    #[test]
    fn validation_normalizes_input() {
        let lead = valid_lead().validated().unwrap();

        assert_eq!(lead.name, "Jane Smith");
        assert_eq!(lead.email, "jane@example.com");
        assert_eq!(lead.phone, "555-123-4567");
        assert_eq!(lead.message, "I want to view this property.");
    }

    #[test]
    fn validation_normalizes_and_accepts_intent() {
        let mut lead = valid_lead();
        lead.intent = Some(" Buy ".to_owned());

        assert_eq!(lead.validated().unwrap().intent.as_deref(), Some("buy"));
    }

    #[test]
    fn validation_rejects_unknown_intent() {
        let mut lead = valid_lead();
        lead.intent = Some("rent".to_owned());

        assert!(lead.validated().is_err());
    }

    #[test]
    fn validation_rejects_empty_name() {
        let mut lead = valid_lead();
        lead.name = " ".to_owned();

        assert!(lead.validated().is_err());
    }

    #[test]
    fn validation_rejects_invalid_email() {
        let mut lead = valid_lead();
        lead.email = "not-an-email".to_owned();

        assert!(lead.validated().is_err());
    }

    #[test]
    fn validation_accepts_phone_only_contact() {
        let mut lead = valid_lead();
        lead.email.clear();
        lead.phone = "916-555-0100".to_owned();

        assert_eq!(lead.validated().unwrap().phone, "916-555-0100");
    }

    #[test]
    fn validation_requires_email_or_phone() {
        let mut lead = valid_lead();
        lead.email.clear();
        lead.phone.clear();

        assert!(lead.validated().is_err());
    }

    #[test]
    fn validation_requires_recorded_consent() {
        let mut lead = valid_lead();
        lead.consent_given = false;

        assert!(lead.validated().is_err());
    }

    #[test]
    fn honeypot_detects_spam() {
        let mut lead = valid_lead();
        lead.website = "https://spam.example".to_owned();

        assert!(lead.is_spam());
    }
}
