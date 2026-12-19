-- Outside lists the worker imports. Their domains arrive as dormant candidates: they enter the
-- review queue only once a submitter sends one too.

create type import_filter as enum ('discord-steam', 'all');

create table import_sources (
    id text primary key,
    name text not null,
    url text not null,
    -- whether a listing here counts as the outside source that makes an entry verified
    independent boolean not null,
    filter import_filter not null,
    -- the category its candidates start in; the reviewer sets the real one
    category category not null,
    enabled boolean not null default true,
    last_run_at timestamptz,
    last_ok_at timestamptz,
    last_error text,
    last_count integer,
    etag text
);

insert into import_sources (id, name, url, independent, filter, category) values
    ('phishing-database', 'Phishing.Database',
        'https://raw.githubusercontent.com/Phishing-Database/Phishing.Database/master/phishing-domains-ACTIVE.txt',
        true, 'discord-steam', 'gift-phishing'),
    ('discord-phishing-links', 'discord-phishing-links',
        'https://raw.githubusercontent.com/nikolaischunk/discord-phishing-links/main/txt/domain-list.txt',
        false, 'all', 'gift-phishing');

-- which entries each source listed at its last successful run
create table import_listings (
    source_id text not null references import_sources on delete cascade,
    entry_id uuid not null references entries on delete cascade,
    last_listed_at timestamptz not null,
    primary key (source_id, entry_id)
);

create index import_listings_entry on import_listings (entry_id);

alter table submissions add column import_source_id text references import_sources on delete set null;
