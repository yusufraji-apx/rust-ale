CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    social_insurance_number TEXT NOT NULL,
    home_address TEXT NOT NULL
);

