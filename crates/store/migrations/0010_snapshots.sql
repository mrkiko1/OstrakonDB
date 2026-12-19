-- The published form of each change, and full snapshots rebuilt hourly.

-- the feed line as the publisher wrote it, so a later change to the entry never rewrites history
alter table changes add column line jsonb;
alter table changes add constraint changes_line check ((seq is null) = (line is null));

-- each snapshot holds every published entry as of its sequence number

create table snapshots (
    id uuid primary key default uuidv7(),
    seq bigint not null,
    file_name text not null unique,
    sha256 bytea not null,
    bytes bigint not null,
    entries bigint not null,
    created_at timestamptz not null default now()
);

create index snapshots_seq on snapshots (seq desc);
