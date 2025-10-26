-- Schema for utility functions and collations, to keep the "public" schema clean
CREATE SCHEMA komik;

-- Unicode collation that effectively ignores all accent and case differences
-- We use this on our username columns to achieve case insensitivity and prevent impersonation through accent characters
CREATE COLLATION komik.ignore_accent_case (
    provider = icu,
    deterministic = false,
    locale = 'und-u-ks-level1'
    );

--
-- Now follow the actual table creation routines
--

-- BEGIN "users" TABLE

CREATE TABLE users
(
    id                      UUID         PRIMARY KEY,

    -- Use special collation to ignore case and accent differences
    username                TEXT         NOT NULL COLLATE komik.ignore_accent_case,
    email                   TEXT         NOT NULL,
    password                TEXT         NOT NULL,

    -- Email confirmation status
    is_email_confirmed      BOOLEAN      NOT NULL DEFAULT FALSE,
    confirmation_token      TEXT,
    confirmation_expires_at TIMESTAMP,

    created_at              TIMESTAMP    NOT NULL DEFAULT NOW(),
    updated_at              TIMESTAMP    NOT NULL DEFAULT NOW()
);

ALTER TABLE users
    ADD CONSTRAINT "uk-users-username"
        UNIQUE (username);

ALTER TABLE users
    ADD CONSTRAINT "uk-users-email"
        UNIQUE (email);

ALTER TABLE users
    ADD CONSTRAINT "uk-users-password"
        UNIQUE (password);

-- END "users" TABLE
