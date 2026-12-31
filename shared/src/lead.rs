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
        self.message = self
            .message
            .replace("\r\n", "\n")
            .replace('\r', "\n")
            .trim()
            .to_owned();
        self.website = self.website.trim().to_owned();
        self.intent = self
            .intent
            .map(|intent| intent.trim().to_ascii_lowercase())
            .filter(|intent| !intent.is_empty());
        self.consent_text = self.consent_text.trim().to_owned();

        let contains_disallowed_control = self
            .name
            .chars()
            .chain(self.email.chars())
            .chain(self.phone.chars())
            .chain(self.website.chars())
            .chain(self.consent_text.chars())
            .chain(self.intent.as_deref().unwrap_or_default().chars())
            .any(char::is_control)
            || self
                .message
                .chars()
                .any(|character| character.is_control() && !matches!(character, '\n' | '\t'));
        if contains_disallowed_control {
            return Err(DomainError::Validation(
                "Contact details must not contain control characters".to_owned(),
            ));
        }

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
    fn validation_normalizes_crlf_and_allows_message_line_breaks() {
        let mut lead = valid_lead();
        lead.name = "\r\n Jane Smith \r\n".to_owned();
        lead.email = "\r\n JANE@example.com \r\n".to_owned();
        lead.phone = "\r\n +44 20 7946 0958 \r\n".to_owned();
        lead.message =
            "\r\nI would like to discuss this property.\r\n\r\nProperty address: London\r\n"
                .to_owned();
        lead.intent = Some("\r\n BUY \r\n".to_owned());
        lead.consent_text = "\r\nConsent text\r\n".to_owned();

        let lead = lead.validated().unwrap();

        assert_eq!(lead.name, "Jane Smith");
        assert_eq!(lead.email, "jane@example.com");
        assert_eq!(lead.phone, "+44 20 7946 0958");
        assert_eq!(
            lead.message,
            "I would like to discuss this property.\n\nProperty address: London"
        );
        assert_eq!(lead.intent.as_deref(), Some("buy"));
        assert_eq!(lead.consent_text, "Consent text");
    }

    #[test]
    fn validation_rejects_non_whitespace_control_characters() {
        let mut lead = valid_lead();
        lead.phone = "555\u{0000}1234".to_owned();

        assert!(matches!(
            lead.validated(),
            Err(DomainError::Validation(message))
                if message == "Contact details must not contain control characters"
        ));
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
