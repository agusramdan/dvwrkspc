use axum::{Router, routing::get};
use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};
use std::{env, net::SocketAddr, path::Path};

fn listen_address(value: &str) -> Result<SocketAddr, std::net::AddrParseError> {
    value.parse()
}

async fn open_database(path: &Path) -> Result<SqlitePool, Box<dyn std::error::Error>> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true);
    let pool = SqlitePool::connect_with(options).await?;
    sqlx::migrate!().run(&pool).await?;
    Ok(pool)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let address = env::var("DVWRKSPC_LISTEN").unwrap_or_else(|_| "127.0.0.1:3000".to_owned());
    let address = listen_address(&address)?;
    let path = env::var("DVWRKSPC_DATABASE_PATH").unwrap_or_else(|_| "dvwrkspc.sqlite3".to_owned());
    let _pool = open_database(Path::new(&path)).await?;
    let listener = tokio::net::TcpListener::bind(address).await?;
    println!("Listening on {}", listener.local_addr()?);
    let app = Router::new().route("/health", get(|| async { "ok" }));
    axum::serve(listener, app).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_listen_addresses() {
        assert!(listen_address("127.0.0.1:3000").is_ok());
        assert!(listen_address("invalid").is_err());
    }

    #[tokio::test]
    async fn migrations_are_repeatable_and_preserve_data() {
        let path =
            std::env::temp_dir().join(format!("dvwrkspc-test-{}.sqlite3", std::process::id()));
        assert!(!path.exists());
        let pool = open_database(&path).await.unwrap();
        sqlx::query("CREATE TABLE test_data (value TEXT NOT NULL)")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO test_data VALUES ('persisted')")
            .execute(&pool)
            .await
            .unwrap();
        pool.close().await;
        let pool = open_database(&path).await.unwrap();
        let value: String = sqlx::query_scalar("SELECT value FROM test_data")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(value, "persisted");
        pool.close().await;
        std::fs::remove_file(path).unwrap();
    }
}
