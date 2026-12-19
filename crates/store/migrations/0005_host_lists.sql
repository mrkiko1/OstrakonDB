-- Hosts the review rules treat specially. Rows are added by admins; both start empty.

-- Never listed, nor anything under them: discord.com, google.com and the like.
create table never_list (
    domain text primary key,
    reason text not null,
    added_by uuid references accounts on delete set null,
    added_at timestamptz not null default now()
);

-- Hosts many people publish under, such as sites.google.com: listed by URL, never as a whole
-- domain. Private suffixes on the Public Suffix List (github.io and the like) need no row, since the
-- list already makes each user's name its own registrable domain.
create table shared_hosts (
    host text primary key,
    reason text not null,
    added_by uuid references accounts on delete set null,
    added_at timestamptz not null default now()
);
