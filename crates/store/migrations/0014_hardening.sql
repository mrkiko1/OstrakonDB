-- A revoked or expired entry that is sent again starts a new review: earlier approvals do not count.
alter table entries add column reopened_at timestamptz;

-- The last sighting consumers were told about, so renewals reach them before their copy expires.
alter table entries add column announced_seen timestamptz;
update entries set announced_seen = last_seen where status in ('confirmed', 'verified');

-- Who decided outlives the account, as in the audit log, so a reviewer can delete theirs.
alter table decisions drop constraint decisions_actor_id_fkey;

-- The console searches inside links, not only from their start.
create extension if not exists pg_trgm;
create index entries_value_trgm on entries using gin (value gin_trgm_ops);

-- Every shortener the server follows is listed by link only. ostrakon-domain names them.
insert into shared_hosts (host, reason)
select unnest(array[
    'bit.ly', 'bitly.com', 'buff.ly', 'cutt.ly', 'goo.su', 'is.gd', 'j.mp', 'ow.ly', 'rb.gy', 'rebrand.ly',
    'shorturl.at', 't.co', 't.ly', 'tiny.cc', 'tinyurl.com', 'v.gd'
]), 'Link shortener'
on conflict (host) do nothing;
