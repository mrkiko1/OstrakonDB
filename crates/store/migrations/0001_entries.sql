-- Every candidate and listed domain, URL and image: one row per normalized value or file hash.
-- Labels come from ostrakon-domain; tests/schema.rs checks they still match.

create type entry_kind as enum ('domain', 'url', 'image');

create type category as enum (
    'casino', 'crypto', 'gift-phishing', 'qr-login', 'fake-staff',
    'investment', 'job-offer', 'adult-bait', 'malware', 'spam'
);

create type entry_status as enum ('candidate', 'confirmed', 'verified', 'rejected', 'revoked', 'expired');

create table entries (
    id uuid primary key default uuidv7(),
    kind entry_kind not null,
    -- normalized domain or URL, null for images
    value text,
    sha256 bytea,
    -- null for a flat image, which has no near hash
    dhash bigint,
    category category not null,
    status entry_status not null default 'candidate',
    first_seen timestamptz not null default now(),
    last_seen timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint entries_shape check (case
        when kind = 'image' then value is null and sha256 is not null and octet_length(sha256) = 32
        else value is not null and sha256 is null and dhash is null
    end),
    constraint entries_adult_bait_images check (not (kind = 'image' and category = 'adult-bait')),
    constraint entries_seen check (last_seen >= first_seen)
);

create unique index entries_value on entries (kind, value) where value is not null;
create unique index entries_sha256 on entries (sha256) where sha256 is not null;

-- Band 0 to 3 of a dHash, 16 bits each. Two hashes within 3 bits share at least one band, so the
-- four indexes below find every near copy without scanning.
create function dhash_band(hash bigint, band int) returns int
    language sql immutable strict parallel safe
    return ((hash >> (16 * band)) & 65535)::int;

create index entries_dhash_band_0 on entries (dhash_band(dhash, 0)) where dhash is not null;
create index entries_dhash_band_1 on entries (dhash_band(dhash, 1)) where dhash is not null;
create index entries_dhash_band_2 on entries (dhash_band(dhash, 2)) where dhash is not null;
create index entries_dhash_band_3 on entries (dhash_band(dhash, 3)) where dhash is not null;
