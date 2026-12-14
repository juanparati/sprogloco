use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::settings::{profile, security};
use crate::http::handlers::{
    ai_settings, alternatives, common_mistakes, private_translations, provider_keys, sessions, speech, speech_settings,
    text_speech, texts, users,
};
use crate::http::middleware::ensure_admin;

pub fn routes(route: &mut Router) {
    route.redirect("/", "/texts");

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route.get("/texts", texts::index);
        route.get("/texts/create", texts::create);
        route.get("/texts/{text}", texts::show);
        route.post("/texts", texts::store);
        route.put("/texts/{text}", texts::update);
        route.delete("/texts/{text}", texts::destroy);
        route.post("/private-translations", private_translations::store);
        route.post("/alternatives", alternatives::store);
        route.post("/texts/{text}/speech", text_speech::store);
        route.post("/speech", speech::store);

        route.get("/common-mistakes", common_mistakes::index);
        route.delete("/common-mistakes/{text_mistake}", common_mistakes::destroy);

        route.redirect("/settings", "/settings/profile");
        route.get("/settings/profile", profile::edit);
        route.patch("/settings/profile", profile::update);
        route.get("/settings/security", security::edit);
        route
            .put("/settings/password", security::update)
            .middleware(Throttle::per_minute(6));
        route.inertia("/settings/appearance", "settings/Appearance");

        route.middleware(ensure_admin).group(|route| {
            route.get("/users", users::index);
            route.post("/users", users::store);
            route.put("/users/{user}", users::update);
            route.delete("/users/{user}", users::destroy);

            route.get("/ai-settings", ai_settings::edit);
            route.put("/ai-settings", ai_settings::update);
            route.put("/ai-settings/keys", provider_keys::update);
            route.delete("/ai-settings/keys/{provider}", provider_keys::destroy);
            route.put("/ai-settings/speech", speech_settings::update);
            route.post("/ai-settings/speech/sample", speech_settings::sample);
        });
    });

    route.fallback(async || laravel::abort(404));
}
