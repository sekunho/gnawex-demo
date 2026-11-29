use deadpool_sqlite::rusqlite::{self, OptionalExtension, Transaction};
use model::{HunterSnuid, User, UserId, Username};
use su_auth::password::PasswordHash;

use crate::sql;

pub struct CreateUser {
    pub username: Username,
    pub password_hash: PasswordHash,
    pub hunter_snuid: HunterSnuid,
}

pub fn create(txn: &Transaction<'_>, new_user: &CreateUser) -> Result<UserId, rusqlite::Error> {
    txn.query_row(
        sql::INSERT_USER_QUERY,
        rusqlite::params![
            new_user.username,
            new_user.password_hash,
            new_user.hunter_snuid
        ],
        |row| row.get(0),
    )
}

pub fn get_by_username(
    txn: &Transaction<'_>,
    username: &Username,
) -> Result<Option<(User, PasswordHash)>, rusqlite::Error> {
    txn.query_row(sql::SELECT_USER_BY_USERNAME_QUERY, [username], |row| {
        Ok((
            User {
                id: row.get("user_id")?,
                username: row.get("username")?,
            },
            row.get("password_hash")?,
        ))
    })
    .optional()
}
