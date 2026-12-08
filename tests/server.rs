use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    process::{Child, Command, Stdio},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn health_endpoint_responds_after_database_initialization() {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let directory = std::env::temp_dir().join(format!("dvwrkspc-{}-{unique}", std::process::id()));
    std::fs::create_dir(&directory).unwrap();
    let child = Command::new(env!("CARGO_BIN_EXE_dvwrkspc"))
        .env("DVWRKSPC_LISTEN", "127.0.0.1:0")
        .env("DVWRKSPC_DATABASE_PATH", directory.join("test.sqlite3"))
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut server = Server(child);
    let stdout = server.0.stdout.take().unwrap();
    let mut line = String::new();
    BufReader::new(stdout).read_line(&mut line).unwrap();
    let address: std::net::SocketAddr = line
        .trim()
        .strip_prefix("Listening on ")
        .expect("missing startup address")
        .parse()
        .unwrap();
    let mut stream = TcpStream::connect_timeout(&address, Duration::from_secs(3)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    stream
        .write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    assert!(response.ends_with("ok"), "{response}");
    drop(server);
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn invalid_listen_address_fails_before_database_creation() {
    let output = Command::new(env!("CARGO_BIN_EXE_dvwrkspc"))
        .env("DVWRKSPC_LISTEN", "invalid")
        .output()
        .unwrap();
    assert!(!output.status.success());
}

#[test]
fn nonexistent_database_parent_fails_startup() {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir()
        .join(format!("dvwrkspc-missing-{}-{unique}", std::process::id()))
        .join("database.sqlite3");
    let output = Command::new(env!("CARGO_BIN_EXE_dvwrkspc"))
        .env("DVWRKSPC_LISTEN", "127.0.0.1:0")
        .env("DVWRKSPC_DATABASE_PATH", path)
        .output()
        .unwrap();
    assert!(!output.status.success());
}

#[tokio::test]
async fn database_and_migrations_survive_server_restart() {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let directory =
        std::env::temp_dir().join(format!("dvwrkspc-restart-{}-{unique}", std::process::id()));
    std::fs::create_dir(&directory).unwrap();
    let database = directory.join("test.sqlite3");

    let mut initial_migrations = None;
    for run in 0..2 {
        let child = Command::new(env!("CARGO_BIN_EXE_dvwrkspc"))
            .env("DVWRKSPC_LISTEN", "127.0.0.1:0")
            .env("DVWRKSPC_DATABASE_PATH", &database)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut server = Server(child);
        let mut line = String::new();
        BufReader::new(server.0.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        assert!(
            line.starts_with("Listening on "),
            "server did not start: {line}"
        );
        drop(server);

        let options = sqlx::sqlite::SqliteConnectOptions::new().filename(&database);
        let pool = sqlx::SqlitePool::connect_with(options).await.unwrap();
        let migrations: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations WHERE success = 1")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert!(migrations > 0);
        if run == 0 {
            initial_migrations = Some(migrations);
            sqlx::query("CREATE TABLE restart_test (value TEXT NOT NULL)")
                .execute(&pool)
                .await
                .unwrap();
            sqlx::query("INSERT INTO restart_test VALUES ('persisted')")
                .execute(&pool)
                .await
                .unwrap();
        } else {
            assert_eq!(Some(migrations), initial_migrations);
            let value: String = sqlx::query_scalar("SELECT value FROM restart_test")
                .fetch_one(&pool)
                .await
                .unwrap();
            assert_eq!(value, "persisted");
        }
        pool.close().await;
    }
    std::fs::remove_dir_all(directory).unwrap();
}
