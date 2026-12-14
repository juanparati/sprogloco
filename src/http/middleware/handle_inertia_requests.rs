use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        let sidebar_open = request.cookie("sidebar_state").is_none_or(|state| state == "true");

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => props! { user },
            sidebarOpen => sidebar_open,
        })
    }
}
