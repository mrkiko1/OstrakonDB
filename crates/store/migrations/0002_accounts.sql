-- People who use the database or review for it. One person per account; everyone logs in with email.

create table accounts (
    id uuid primary key default uuidv7(),
    -- normalized by ostrakon-domain: lowercase, domain in punycode
    email text not null,
    -- an Argon2id hash in PHC string form
    password_hash text not null,
    email_confirmed_at timestamptz,
    -- optional, linked in dashboard settings; never the ID of an accused user
    discord_id bigint,
    discord_linked_at timestamptz,
    created_at timestamptz not null default now(),
    constraint accounts_email_lower check (email = lower(email)),
    constraint accounts_discord_id check (discord_id > 0),
    constraint accounts_discord_link check ((discord_id is null) = (discord_linked_at is null))
);

create unique index accounts_email on accounts (email);
create unique index accounts_discord on accounts (discord_id) where discord_id is not null;

create type staff_role as enum ('reviewer', 'admin');

create table staff (
    account_id uuid primary key references accounts on delete cascade,
    role staff_role not null,
    added_by uuid references accounts on delete set null,
    added_at timestamptz not null default now()
);

create table api_keys (
    id uuid primary key default uuidv7(),
    account_id uuid not null references accounts on delete cascade,
    name text not null,
    -- SHA-256 of the secret: keys are long and random, so a fast hash is safe and keeps lookups fast
    secret_hash bytea not null,
    -- the last characters of the key, shown in the dashboard
    hint text not null,
    -- each bot's key is approved to submit on its own; null means lookups only
    submit_approved_at timestamptz,
    submit_approved_by uuid references accounts on delete set null,
    created_at timestamptz not null default now(),
    last_used_at timestamptz,
    revoked_at timestamptz,
    constraint api_keys_secret_hash check (octet_length(secret_hash) = 32),
    constraint api_keys_approval check (submit_approved_by is null or submit_approved_at is not null)
);

create unique index api_keys_secret_hash on api_keys (secret_hash);
create index api_keys_account on api_keys (account_id);
