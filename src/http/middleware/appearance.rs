use laravel::http::{Next, middleware};
use laravel::prelude::*;

#[middleware]
pub async fn handle_appearance(request: Request, next: Next) -> Response {
    let appearance = request.cookie("appearance").unwrap_or_else(|| "system".to_owned());

    laravel::view::share("appearance", appearance);

    next.run(request).await
}
