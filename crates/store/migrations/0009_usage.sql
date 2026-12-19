-- Lookups per account and day. The month's count is the sum of its days.

create table usage_daily (
    account_id uuid not null references accounts on delete cascade,
    day date not null,
    lookups bigint not null check (lookups >= 0),
    primary key (account_id, day)
);
