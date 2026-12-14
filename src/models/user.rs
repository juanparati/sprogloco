use laravel::auth::Access;
use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::support::SelectOption;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[default]
    pub is_admin: bool,
    #[default]
    pub explanation_language: ExplanationLanguage,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
pub enum ExplanationLanguage {
    #[default]
    #[serde(rename = "en")]
    English,
    #[serde(rename = "es")]
    Spanish,
    #[serde(rename = "ro")]
    Romanian,
    #[serde(rename = "da")]
    Danish,
}

impl ExplanationLanguage {
    pub const ALL: [Self; 4] = [Self::English, Self::Spanish, Self::Romanian, Self::Danish];

    pub fn label(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Spanish => "Spanish",
            Self::Romanian => "Romanian",
            Self::Danish => "Danish",
        }
    }

    pub fn options() -> Vec<SelectOption<Self>> {
        Self::ALL
            .into_iter()
            .map(|language| SelectOption {
                value: language,
                label: language.label(),
            })
            .collect()
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn admin(user: &User) -> bool {
        user.is_admin
    }

    pub fn delete(user: &User, target: &User) -> Access {
        if user.id == target.id {
            return Access::deny("You can't delete your own account.");
        }

        Access::allow()
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| user.is_admin(true))
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
