use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::config::services::SmtpMailer;
use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::mail::SmtpTransport;
use crate::models::{TwillUser, User};
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(oxidize_laravel::OxidizeServiceProvider);
            providers.add(oxidize_laravel::PhpAuthServiceProvider::<User>::new());
            // Twill-админка логинится отдельным guard'ом `twill_users` (таблица twill_users).
            providers.add(
                oxidize_laravel::PhpAuthServiceProvider::<TwillUser>::new().guard("twill_users"),
            );
        })
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
        .with_config(|config, _env| {
            // Своя почта: PHP-сайт шлёт письма timeweb SMTP, а Laravel Rust поставляет
            // только resend/ses/log/failover — регистрируем драйвер `smtp` с своим транспортом.
            config.mail.add_mailer("smtp", laravel::config::mail::MailerConfig::custom("smtp"));
        })
        .with_services(|app| {
            app.mail().extend("smtp", async |app, _mailer| {
                let config = app.config().section::<SmtpMailer>();

                Ok(SmtpTransport::from_config(config)?)
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
