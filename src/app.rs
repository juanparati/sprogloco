use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::config::proxies::Proxies;
use crate::http::middleware::{HandleInertiaRequests, handle_appearance};
use crate::models::User;
use crate::routes;
use crate::support::password_rule;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).api(routes::api::routes).health("/up");
        })
        .with_views(|views, config| {
            views.share("name", config.app.name.clone());
        })
        .with_services(|app| {
            app.instance(password_rule(&app.config().app.env));
        })
        .with_errors(|errors, _| {
            // API keys typed on the AI settings page must not be copied into the session.
            errors.dont_flash(["keys"]);
        })
        .with_middleware(|middleware, config| {
            // Behind a proxy that terminates HTTPS, redirects would otherwise point at http://,
            // which the browser refuses to follow from an https page.
            middleware.trust_proxies(&config.section::<Proxies>().trusted);

            // The browser reads these cookies to apply the theme before the page renders.
            middleware.replace(EncryptCookies::except(["appearance", "sidebar_state"]));

            middleware.web(|web| {
                web.append(handle_appearance)
                    .append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
