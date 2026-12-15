use identity_domain::valueobject::Username;
use rstest::rstest;

#[rstest]
#[case::blank_value("", "Value cannot be empty")]
#[case::empty_value("        ", "Value cannot be empty")]
fn from_str_with_invalid_value(#[case] value: &str, #[case] expected_err: &str) {
    // Act
    let actual: Result<Username, &str> = Username::from_str(value);

    // Assert
    assert!(actual.is_err());
    assert!(actual.unwrap_err().eq(expected_err));
}

#[rstest]
#[case::correct_value("CELESTE", "CELESTE")]
#[case::not_trimmed_value("   MORGANE ", "MORGANE")]
#[case::not_trimmed_not_uppercase_value("   aLIcia   ", "ALICIA")]
fn from_str_with_valid_value(#[case] value: &str, #[case] expected_value: &str) {
    // Act
    let actual: Result<Username, &str> = Username::from_str(value);

    // Assert
    assert!(actual.is_ok());
    assert_eq!(actual.unwrap().value, expected_value);
}

#[rstest]
#[case::blank_value("", "Value cannot be empty")]
#[case::empty_value("        ", "Value cannot be empty")]
fn from_string_with_invalid_value(#[case] value: String, #[case] expected_err: &str) {
    // Act
    let actual: Result<Username, &str> = Username::from_string(value);

    // Assert
    assert!(actual.is_err());
    assert_eq!(actual.unwrap_err(), expected_err);
}

#[rstest]
#[case::correct_value("CELESTE", "CELESTE")]
#[case::not_trimmed_value("   MORGANE ", "MORGANE")]
#[case::not_trimmed_not_uppercase_value("   aLIcia   ", "ALICIA")]
fn from_string_with_valid_value(#[case] value: String, #[case] expected_value: &str) {
    // Act
    let actual: Result<Username, &str> = Username::from_string(value);

    // Assert
    assert!(actual.is_ok());
    assert_eq!(actual.unwrap().value, expected_value);
}

#[rstest]
#[case::blank_value("", "Value cannot be empty")]
#[case::empty_value("        ", "Value cannot be empty")]
fn try_into_with_invalid_value(#[case] value: &str, #[case] expected_err: &str) {
    // Act
    let actual: Result<Username, &str> = value.try_into();

    // Assert
    assert!(actual.is_err());
    assert_eq!(actual.unwrap_err(), expected_err);
}

#[rstest]
#[case::correct_value("CELESTE", "CELESTE")]
#[case::not_trimmed_value("   MORGANE ", "MORGANE")]
#[case::not_trimmed_not_uppercase_value("   aLIcia   ", "ALICIA")]
fn try_into_with_valid_value(#[case] value: &str, #[case] expected_value: &str) {
    // Act
    let actual: Result<Username, &str> = value.try_into();

    // Assert
    assert!(actual.is_ok());
    assert_eq!(actual.unwrap().value, expected_value);
}
