use std::sync::LazyLock;

use su_auth::password::PasswordHash;

static PEPPER: LazyLock<String> = LazyLock::new(|| {
    std::env::var("APP_PASSWORD_PEPPER").expect("APP_PASSWORD_PEPPER is not present")
});

pub static ARGON2: LazyLock<argon2::Argon2<'static>> = LazyLock::new(|| {
    argon2::Argon2::new_with_secret(
        PEPPER.as_bytes(),
        argon2::Algorithm::default(),
        argon2::Version::default(),
        argon2::Params::default(),
    )
    .expect("APP_PASSWORD_PEPPER is too long")
});

pub(crate) static DUMMY_HASH: LazyLock<PasswordHash> =
    LazyLock::new(|| PasswordHash::argon2_dummy_hash(&ARGON2));
