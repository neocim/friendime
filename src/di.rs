use froodi::async_impl::{Container, TypedContainer, TypedContainerExt as _};
use froodi::{Inject, InstantiateErrorKind, ResolveErrorKind, fragment, registry};
use sea_orm::{ConnectOptions, Database, DatabaseConnection};
use tracing::{debug, error, info};

use crate::config::{self, Config};

pub async fn init(cfg: Config) -> Result<Container, ResolveErrorKind> {
    let container = TypedContainer::new(registry! {
        extend_fragment(configuration!(cfg), infrastructure!()),
    });

    if let Err(err) = container.get::<DatabaseConnection>().await {
        container.close().await;
        return Err(err);
    }
    Ok(container.into_container())
}

#[fragment(pub configuration(cfg))]
registry! {
    use froodi::{DefaultScope::App, instance};

    provide(App, instance(cfg.postgres)),
}

#[fragment(pub infrastructure())]
registry! {
    use froodi::DefaultScope::App;

    provide(App, create_database_conn),
}

async fn create_database_conn(
    Inject(cfg): Inject<config::Postgres>,
) -> Result<DatabaseConnection, InstantiateErrorKind> {
    let mut options = ConnectOptions::new(cfg.get_postgres_url());
    options.sqlx_logging(false);

    debug!("Creating database connection pool");
    match Database::connect(options).await {
        Ok(conn) => {
            info!("Database connection pool created");
            Ok(conn)
        }
        Err(err) => {
            error!(%err, "Create database connection error");
            Err(InstantiateErrorKind::Custom(err.into()))
        }
    }
}
