-- The feed's outbox. A row gets its sequence number from the one publisher task, in the order the
-- publisher sees rows committed, so a slow transaction never lands behind a consumer that already
-- read past its number.

create type change_op as enum ('upsert', 'remove');

create table changes (
    id bigint generated always as identity primary key,
    entry_id uuid not null references entries,
    op change_op not null,
    created_at timestamptz not null default now(),
    seq bigint unique,
    published_at timestamptz,
    constraint changes_published check ((seq is null) = (published_at is null))
);

create index changes_unpublished on changes (id) where seq is null;
