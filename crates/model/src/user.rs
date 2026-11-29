use deadpool_sqlite::rusqlite::{self, ToSql, types::FromSql};

#[derive(Clone, Debug)]
pub struct HunterSnuid(String);

impl HunterSnuid {
    pub const MAX: usize = 64;

    pub fn new(snuid: String) -> Result<Self, HunterSnuidError> {
        if snuid.is_empty() {
            Err(HunterSnuidError::BelowMinLength)
        } else if snuid.len() > Self::MAX {
            Err(HunterSnuidError::ExceededMaxLength)
        } else if !snuid
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        {
            Err(HunterSnuidError::InvalidCharacters)
        } else {
            Ok(Self(snuid))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug)]
pub enum HunterSnuidError {
    BelowMinLength,
    ExceededMaxLength,
    InvalidCharacters,
}

impl std::str::FromStr for HunterSnuid {
    type Err = HunterSnuidError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value.to_string())
    }
}

impl ToSql for HunterSnuid {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        self.0.to_sql()
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Username(String);

impl Username {
    pub const MIN: usize = 3;
    pub const MAX: usize = 32;

    pub fn new(username: String) -> Result<Self, UsernameError> {
        if username.len() < Self::MIN {
            Err(UsernameError::BelowMinLength)
        } else if username.len() > Self::MAX {
            Err(UsernameError::ExceededMaxLength)
        } else if !username
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        {
            Err(UsernameError::InvalidCharacters)
        } else {
            Ok(Self(username))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug)]
pub enum UsernameError {
    BelowMinLength,
    ExceededMaxLength,
    InvalidCharacters,
}

impl std::str::FromStr for Username {
    type Err = UsernameError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value.to_string())
    }
}

impl ToSql for Username {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        self.0.to_sql()
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct UserId(i64);

impl UserId {
    pub fn new(id: i64) -> Self {
        Self(id)
    }
}

impl std::fmt::Display for UserId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl ToSql for UserId {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        self.0.to_sql()
    }
}

impl FromSql for UserId {
    fn column_result(value: rusqlite::types::ValueRef<'_>) -> rusqlite::types::FromSqlResult<Self> {
        let id = value.as_i64()?;
        Ok(Self(id))
    }
}

#[derive(Clone, Debug)]
pub struct User {
    pub id: UserId,
    pub username: String,
}

impl std::fmt::Display for User {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.username)
    }
}
