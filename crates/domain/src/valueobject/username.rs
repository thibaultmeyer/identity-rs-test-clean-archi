use std::fmt::Display;
use std::str::FromStr;

/// Represents a validated and normalised username.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Username {
    pub value: String,
}

impl Username {
    /// Creates a new [`Username`] from a string slice (`&str`).
    ///
    /// Leading and trailing whitespace is removed, and the text is
    /// converti en majuscules.
    ///
    /// # Errors
    ///
    /// Returns an error if the supplied string is empty or contains only whitespace.
    ///
    /// # Exemples
    ///
    /// ```
    /// # use identity_domain::valueobject::Username;
    /// let username = Username::from_str("  alice  ").unwrap();
    /// assert_eq!(username.as_str(), "ALICE");
    ///
    /// assert!(Username::from_str("   ").is_err());
    /// `
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(value: &str) -> Result<Self, &'static str> {
        <Self as FromStr>::from_str(value)
    }

    /// Creates a new [`Username`] from a [`String`].
    ///
    /// Delegates validation and normalisation to [`Username::from_str`].
    ///
    /// # Errors
    ///
    /// Returns an error if the supplied string is empty or contains only whitespace.
    pub fn from_string(value: String) -> Result<Self, &'static str> {
        Self::from_str(&value)
    }

    /// Returns the normalised username as a string slice (`&str`).
    pub fn as_str(&self) -> &str {
        &self.value
    }
}

impl Display for Username {
    /// Formats the username for display.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", self.value)
    }
}

impl FromStr for Username {
    type Err = &'static str;

    /// Creates a new [`Username`] from a string slice (`&str`).
    ///
    /// Leading and trailing whitespace is removed, and the text is
    /// converti en majuscules.
    ///
    /// # Errors
    ///
    /// Returns an error if the supplied string is empty or contains only whitespace.
    ///
    /// # Exemples
    ///
    /// ```
    /// # use identity_domain::valueobject::Username;
    /// let username = Username::from_str("  alice  ").unwrap();
    /// assert_eq!(username.as_str(), "ALICE");
    ///
    /// assert!(Username::from_str("   ").is_err());
    /// ```
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let v = value.trim();
        if v.is_empty() {
            return Err("Value cannot be empty");
        }

        Ok(Self { value: v.trim().to_uppercase() })
    }
}

impl TryFrom<&str> for Username {
    type Error = &'static str;

    /// Creates a new [`Username`] from a string slice (`&str`).
    ///
    /// Leading and trailing whitespace is removed, and the text is
    /// converti en majuscules.
    ///
    /// # Errors
    ///
    /// Returns an error if the supplied string is empty or contains only whitespace.
    ///
    /// # Exemples
    ///
    /// ```
    /// # use identity_domain::valueobject::Username;
    /// let username = Username::try_from("  alice  ").unwrap();
    /// assert_eq!(username.as_str(), "ALICE");
    ///
    /// assert!(Username::from_str("   ").is_err());
    /// ```
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let v = value.trim();
        if v.is_empty() {
            return Err("Value cannot be empty");
        }
        Ok(Self { value: v.to_uppercase() })
    }
}
