use laravel::config::app::Environment;
use laravel::validation::PasswordRule;
use serde::Serialize;

/// An option of a `<select>` input, where the value is the enum variant the option stands for.
#[derive(Debug, Serialize)]
pub struct SelectOption<T> {
    pub value: T,
    pub label: &'static str,
}

/// A message the next page shows once, flashed as Inertia's `toast`.
#[derive(Debug, Serialize)]
pub struct Toast {
    pub r#type: &'static str,
    pub message: String,
}

impl Toast {
    pub fn success(message: impl Into<String>) -> Self {
        Self {
            r#type: "success",
            message: message.into(),
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self {
            r#type: "error",
            message: message.into(),
        }
    }
}

/// The password requirements the application enforces, used by the `password` validation
/// rule and announced to the browser's password generator.
pub fn password_rule(environment: &Environment) -> PasswordRule {
    if environment.is_production() {
        PasswordRule::min(12).letters().mixed_case().numbers().symbols()
    } else {
        PasswordRule::min(8)
    }
}

/// The same requirements in the format Safari's `passwordrules` attribute expects.
pub fn password_rules_attribute() -> &'static str {
    if laravel::config().app.env.is_production() {
        "minlength: 12; required: lower; required: upper; required: digit; required: special;"
    } else {
        "minlength: 8;"
    }
}
