use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::UserPolicy;

#[middleware]
pub async fn ensure_admin(request: Request, next: Next) -> laravel::Result<Response> {
    request.authorize(UserPolicy::admin, ()).await?;

    Ok(next.run(request).await)
}
