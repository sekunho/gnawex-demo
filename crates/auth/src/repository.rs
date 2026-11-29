use deadpool_sqlite::rusqlite::{self, ToSql, Transaction};
use model::User;
use su_auth::session::{SessionTokenHash, UserSession};
use su_sqlite::query::generate_value_rows;

use crate::{SqliteBackend, session::Session, sql};

pub fn get_session(
    txn: &Transaction<'_>,
    token: SessionTokenHash,
) -> Result<Option<UserSession<SqliteBackend>>, rusqlite::Error> {
    let mut statement = txn.prepare_cached(sql::SELECT_USER_SESSION_BY_TOKEN_HASH_QUERY)?;
    let mut rows = statement.query_map([token], |row| {
        let user_id = row.get("user_id")?;
        Ok(UserSession {
            session: Session {
                token_hash: token,
                user_id,
                created_at: row.get("created_at")?,
                expires_at: row.get("expires_at")?,
            },
            user: User {
                id: user_id,
                username: row.get("username")?,
            },
        })
    })?;
    rows.next().transpose()
}

pub fn create_session(txn: &Transaction<'_>, session: &Session) -> Result<(), rusqlite::Error> {
    txn.execute(
        sql::INSERT_SESSION_QUERY,
        rusqlite::params![
            session.token_hash,
            session.user_id,
            session.created_at,
            session.expires_at,
        ],
    )?;
    Ok(())
}

pub fn delete_session_by_token_hash(
    txn: &Transaction<'_>,
    token: SessionTokenHash,
) -> Result<usize, rusqlite::Error> {
    txn.execute(
        sql::DELETE_SESSION_BY_TOKEN_HASH_QUERY,
        rusqlite::params![token],
    )
}

pub fn delete_sessions_by_user(
    txn: &Transaction<'_>,
    user_id: model::UserId,
) -> Result<usize, rusqlite::Error> {
    txn.execute(sql::DELETE_SESSIONS_BY_USER_QUERY, [user_id])
}

pub fn delete_expired_sessions(txn: &Transaction<'_>, now: i64) -> Result<usize, rusqlite::Error> {
    txn.execute(sql::DELETE_EXPIRED_SESSIONS_QUERY, [now])
}

pub fn update_session_expiry(
    txn: &Transaction<'_>,
    sessions: &[Session],
) -> Result<usize, rusqlite::Error> {
    if sessions.is_empty() {
        return Ok(0);
    }

    let values = generate_value_rows(sessions.len(), 2);
    let query = format!(
        include_str!("sql/update_session_expiry.sql"),
        values = values
    );
    let params = sessions
        .iter()
        .flat_map(|session| [&session.token_hash as &dyn ToSql, &session.expires_at]);

    txn.prepare_cached(&query)?
        .execute(rusqlite::params_from_iter(params))
}

#[cfg(test)]
mod tests {
    use deadpool_sqlite::rusqlite::{self, Connection};

    const DEPLOY: &str = include_str!("../../../sql/migrations/deploy/20261126141900_auth.sql");

    fn migrated() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(DEPLOY).unwrap();
        conn
    }

    #[test]
    fn deploy_applies_cleanly() {
        let conn = migrated();
        let tables: Vec<String> = conn
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();

        assert_eq!(tables, vec!["session", "user", "verification_code"]);
    }

    #[test]
    fn session_round_trips_against_its_user() {
        let conn = migrated();
        conn.execute(
            "INSERT INTO user (user_id, hunter_snuid, username, password_hash) VALUES (1, '1', 'alice', '$argon2id$x')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO session (token_hash, user_id, created_at, expires_at)
             VALUES (?1, 1, 100, 200)",
            rusqlite::params![[7u8; 32].as_slice()],
        )
        .unwrap();

        let (username, expires_at): (String, i64) = conn
            .query_row(
                "SELECT u.username, s.expires_at
                 FROM session s JOIN user u ON u.user_id = s.user_id
                 WHERE s.token_hash = ?1",
                rusqlite::params![[7u8; 32].as_slice()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();

        assert_eq!(username, "alice");
        assert_eq!(expires_at, 200);
    }

    #[test]
    fn deleting_a_user_takes_their_verification_code() {
        let conn = migrated();
        conn.pragma_update(None, "foreign_keys", true).unwrap();
        conn.execute(
            "INSERT INTO user (user_id, hunter_snuid, username, password_hash) VALUES (1, '1', 'alice', '$argon2id$x')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO verification_code (user_id, code, expires_at) VALUES (1, '123456', 200)",
            [],
        )
        .unwrap();

        conn.execute("DELETE FROM user WHERE user_id = 1", [])
            .unwrap();

        let remaining: i64 = conn
            .query_row("SELECT count(*) FROM verification_code", [], |row| {
                row.get(0)
            })
            .unwrap();

        assert_eq!(remaining, 0);
    }

    #[test]
    fn deleting_a_user_takes_their_sessions() {
        let conn = migrated();
        conn.pragma_update(None, "foreign_keys", true).unwrap();
        conn.execute(
            "INSERT INTO user (user_id, hunter_snuid, username, password_hash) VALUES (1, '1', 'alice', '$argon2id$x')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO session (token_hash, user_id, created_at, expires_at)
             VALUES (?1, 1, 100, 200)",
            rusqlite::params![[7u8; 32].as_slice()],
        )
        .unwrap();

        conn.execute("DELETE FROM user WHERE user_id = 1", [])
            .unwrap();

        let remaining: i64 = conn
            .query_row("SELECT count(*) FROM session", [], |row| row.get(0))
            .unwrap();

        assert_eq!(remaining, 0);
    }
}
