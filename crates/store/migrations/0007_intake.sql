-- Submissions, the encrypted review copies of images, and reviewers' hold on queue items.

alter table entries add column status_changed_at timestamptz not null default now();

create index entries_candidates on entries (first_seen) where status = 'candidate';

create table submissions (
    id uuid primary key default uuidv7(),
    entry_id uuid not null references entries on delete cascade,
    -- the key that sent it; null for imports, or once the key is deleted
    api_key_id uuid references api_keys on delete set null,
    created_at timestamptz not null default now()
);

create index submissions_entry on submissions (entry_id);
create index submissions_key on submissions (api_key_id, created_at desc);

-- One review copy per entry, and one per image appeal. The file is deleted before its row.
create table evidence (
    id uuid primary key default uuidv7(),
    entry_id uuid not null references entries on delete cascade,
    -- set for a copy attached to an appeal; its foreign key comes with the appeals table
    appeal_id uuid,
    -- a random name in the evidence directory
    file_name text not null unique,
    -- the file's own key, sealed with the server's master key
    sealed_key bytea not null,
    media_type text not null,
    -- what the submitter read from the picture, deleted with the copy
    text_read text,
    qr_target text,
    delete_after timestamptz not null,
    created_at timestamptz not null default now()
);

create unique index evidence_review on evidence (entry_id) where appeal_id is null;
create index evidence_delete_after on evidence (delete_after);

-- A reviewer holds an item for a few minutes, so two people never decide it at once.
create table claims (
    entry_id uuid primary key references entries on delete cascade,
    account_id uuid not null references accounts on delete cascade,
    until timestamptz not null
);
