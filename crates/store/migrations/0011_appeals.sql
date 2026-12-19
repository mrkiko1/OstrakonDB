-- Appeals against entries. No email address is collected: status is read through a secret link.

create type appeal_status as enum ('open', 'upheld', 'denied');

create type appeal_proof as enum ('dns', 'none');

create table appeals (
    id uuid primary key default uuidv7(),
    entry_id uuid not null references entries on delete cascade,
    -- the account that filed it, when signed in
    account_id uuid references accounts on delete set null,
    -- SHA-256 of the secret in the status link
    secret_hash bytea not null unique,
    proof appeal_proof not null,
    -- the TXT value the owner places at _ostrakon.<domain>
    dns_token text,
    dns_verified_at timestamptz,
    reason text not null,
    status appeal_status not null default 'open',
    reply text,
    decided_by uuid references accounts on delete set null,
    decided_at timestamptz,
    created_at timestamptz not null default now(),
    constraint appeals_decided check ((status = 'open') = (decided_at is null)),
    constraint appeals_dns check ((proof = 'dns') = (dns_token is not null))
);

create index appeals_open on appeals (created_at) where status = 'open';
create index appeals_account on appeals (account_id, created_at desc);
create index appeals_entry on appeals (entry_id);

alter table evidence add constraint evidence_appeal foreign key (appeal_id) references appeals on delete cascade;
