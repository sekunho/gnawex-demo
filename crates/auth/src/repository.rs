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
