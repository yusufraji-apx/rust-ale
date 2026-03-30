# Rust application-level encryption (ALE)

This repository is an __experiment__.
It demonstrates how to achieve _app-level encryption_ for a web server,
encrypting some/all of the database fields at rest.
This experiment relies on Rocket, sqlx + sqlite.
The objective is to discover an idiomatic approach to achieving _ALE_.

There are two approaches I think could be used to achieve this:

1. The naive approach: involves encrypting/decrpting the necessary db fields 
   just before reading/after writing to the database.
   This approach tends to lead to repetition and relies on programmer 
   discipline, which cannot be guaranteed.

1. Working with the type system: a new type `EncryptedString` can be created 
   with custom implementation of `sqlx::Encode` and `sqlx::Decode`.
   This ensures encryption & decryption always happens at the database boundary 
   (guaranteed) by the type sytem. 
   However, some information required for encryption/decryption are stateful, 
   while the traits `sqlx::Encode` & `sqlx::Decode` are stateless.

## Using this
Start up the server with `cargo run`.
Rocket should launch and served at `localhost:8080` unless changed in the config.

Using your favourite http client, send:

- a get request to `/users/list` to get all the users in the database (example: `curl localhost:8080/users/list`)
- a get request to `/users/read/<id>` to get a user with _id_ (example: `curl localhost:8080/users/read/1`)
- a post request to `/users/create` to create a new user (example: `curl -X POST http://127.0.0.1:8080/users/create -H "Content-Type: application/json" -d '{"name": "John Doe", "social_insurance_number": "01234", "home_address": "221B Baker Street" }'`)

 
