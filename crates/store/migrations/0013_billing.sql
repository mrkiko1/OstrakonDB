-- Partner: Polar subscriptions, the webhook deliveries already handled, and admins' grants.

create type subscription_status as enum (
    'incomplete', 'incomplete_expired', 'trialing', 'active', 'past_due', 'canceled', 'unpaid'
);

create type billing_interval as enum ('month', 'year');

create table subscriptions (
    polar_id text primary key,
    account_id uuid not null references accounts on delete cascade,
    status subscription_status not null,
    interval billing_interval,
    current_period_end timestamptz,
    cancel_at_period_end boolean not null default false,
    -- Polar's modification time of the state stored here; an older delivery is ignored
    polar_modified_at timestamptz not null,
    updated_at timestamptz not null default now()
);

create index subscriptions_account on subscriptions (account_id);

-- Polar may deliver an event more than once; each webhook-id is handled once
create table webhook_events (
    id text primary key,
    received_at timestamptz not null default now()
);

create table partner_grants (
    account_id uuid primary key references accounts on delete cascade,
    granted_by uuid references accounts on delete set null,
    reason text not null,
    granted_at timestamptz not null default now()
);

create type plan as enum ('free', 'partner');

-- The one place a plan is decided. tests/billing.rs checks the statuses against ostrakon-domain.
create view account_plans as
select
    a.id as account_id,
    case
        when exists (select 1 from partner_grants g where g.account_id = a.id)
            or exists (select 1 from subscriptions s where s.account_id = a.id and s.status in ('active', 'trialing'))
        then 'partner'::plan
        else 'free'::plan
    end as plan
from accounts a;
