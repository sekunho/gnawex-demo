use std::error::Error;

use database::error::DatabaseError;

#[derive(Debug)]
pub enum AuthenticateError {
    InvalidCredentials,
    Database(DatabaseError),
}

impl std::fmt::Display for AuthenticateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuthenticateError::InvalidCredentials => write!(f, "invalid credentials"),
            AuthenticateError::Database(err) => write!(f, "{err}"),
        }
    }
}

impl Error for AuthenticateError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            AuthenticateError::InvalidCredentials => None,
            AuthenticateError::Database(err) => Some(err),
        }
    }
}

impl From<DatabaseError> for AuthenticateError {
    fn from(err: DatabaseError) -> Self {
        Self::Database(err)
    }
}
