-- Sessions, mailed links, staff second factors and Discord linking.

alter table accounts add column password_changed_at timestamptz not null default now();

create type session_scope as enum ('site', 'staff');

create table sessions (
    id uuid primary key default uuidv7(),
    account_id uuid not null references accounts on delete cascade,
    scope session_scope not null,
    -- SHA-256 of the cookie's secret
    secret_hash bytea not null unique,
    -- a staff session works only once the second factor is entered
    second_factor_at timestamptz,
    created_at timestamptz not null default now(),
    last_seen_at timestamptz not null default now(),
    constraint sessions_secret_hash check (octet_length(secret_hash) = 32)
);

create index sessions_account on sessions (account_id);

create type email_purpose as enum ('confirm', 'reset');

create table email_tokens (
    secret_hash bytea primary key,
    account_id uuid not null references accounts on delete cascade,
    purpose email_purpose not null,
    expires_at timestamptz not null,
    created_at timestamptz not null default now()
);

create index email_tokens_account on email_tokens (account_id, purpose);

create table totp_secrets (
    account_id uuid primary key references accounts on delete cascade,
    -- sealed with the server's master key
    sealed_secret bytea not null,
    confirmed_at timestamptz,
    -- the last time step accepted, so each code works once
    last_step bigint not null default 0,
    created_at timestamptz not null default now()
);

-- the state of a Discord link in progress
create table oauth_states (
    secret_hash bytea primary key,
    account_id uuid not null references accounts on delete cascade,
    expires_at timestamptz not null
);
