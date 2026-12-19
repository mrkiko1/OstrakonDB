-- Who decided what about an entry, and who has seen it since.

create type actor_kind as enum ('human', 'agent');

create type verdict as enum ('confirm', 'reject', 'purge', 'revoke');

create table decisions (
    id uuid primary key default uuidv7(),
    entry_id uuid not null references entries on delete cascade,
    actor_id uuid not null references accounts,
    actor_kind actor_kind not null,
    verdict verdict not null,
    created_at timestamptz not null default now()
);

create index decisions_entry on decisions (entry_id);

-- one row per entry, submitting key and day, however often it was seen that day
create table sightings (
    entry_id uuid not null references entries on delete cascade,
    api_key_id uuid not null references api_keys on delete cascade,
    day date not null,
    primary key (entry_id, api_key_id, day)
);
