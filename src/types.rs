use rocket_db_pools::Connection;
use rocket_db_pools::Database;
use serde::Deserialize;

use serde::Serialize;
use sqlx::FromRow;
use sqlx::Sqlite;
use sqlx::SqlitePool;
use sqlx::Type;

use crate::crypt::Crypt;
use crate::get_crypt;

#[derive(Database)]
#[database("db")]
pub struct Db(SqlitePool);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedString(pub String);

impl Type<Sqlite> for EncryptedString {
    fn type_info() -> <Sqlite as sqlx::Database>::TypeInfo {
        <String as Type<Sqlite>>::type_info()
    }
}

impl<'q> sqlx::Encode<'q, Sqlite> for EncryptedString {
    fn encode_by_ref(
        &self,
        buf: &mut <Sqlite as sqlx::database::HasArguments<'q>>::ArgumentBuffer,
    ) -> sqlx::encode::IsNull {
        let crypt = get_crypt();
        let encrypted = crypt.encrypt(&self.0);

        <String as sqlx::Encode<Sqlite>>::encode_by_ref(&encrypted, buf)
    }
}

impl<'r> sqlx::Decode<'r, Sqlite> for EncryptedString {
    fn decode(
        value: <Sqlite as sqlx::database::HasValueRef<'r>>::ValueRef,
    ) -> Result<Self, sqlx::error::BoxDynError> {
        let crypt = get_crypt();

        let encrypted = <String as sqlx::Decode<Sqlite>>::decode(value)?;

        let decrypted = crypt.decrypt(&encrypted);

        Ok(Self(decrypted))
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(crate = "rocket::serde")]
pub struct NewUser {
    pub name: String,
    pub social_insurance_number: EncryptedString,
    pub home_address: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub social_insurance_number: EncryptedString,
    pub home_address: String,
}

impl User {
    pub async fn create(
        user: NewUser,
        crypt: &Crypt,
        mut db: Connection<Db>,
    ) -> Result<User, sqlx::Error> {
        // Encrypt the secret (naively) before writing to db
        let home_address_encrypted = crypt.encrypt(&user.home_address);

        let mut user: User = sqlx::query_as(
            r#"
                INSERT INTO users (name, social_insurance_number, home_address) VALUES (?, ?, ?)
                RETURNING id, name, social_insurance_number, home_address
            "#,
        )
        .bind(user.name)
        .bind(user.social_insurance_number)
        .bind(home_address_encrypted)
        .fetch_one(&mut **db)
        .await?;

        // Decrypt the secret (naively) before returning to caller
        user.home_address = crypt.decrypt(&user.home_address);

        Ok(user)
    }

    pub async fn get_one(
        id: i64,
        crypt: &Crypt,
        mut db: Connection<Db>,
    ) -> Result<User, sqlx::Error> {
        let mut user: User = sqlx::query_as(
            r#"
            SELECT * FROM users WHERE id = ?
                
            "#,
        )
        .bind(id)
        .fetch_one(&mut **db)
        .await?;

        // Decrypt the secret (naively) before returning to caller
        user.home_address = crypt.decrypt(&user.home_address);

        Ok(user)
    }

    pub async fn get_all(mut db: Connection<Db>) -> Result<Vec<User>, sqlx::Error> {
        let users: Vec<User> = sqlx::query_as(
            r#"
                SELECT * FROM users
            "#,
        )
        .fetch_all(&mut **db)
        .await?;

        Ok(users)
    }
}
