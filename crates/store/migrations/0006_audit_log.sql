-- Every staff and system action, append only: updates, deletes and truncation are refused.

create table audit_log (
    id bigint generated always as identity primary key,
    at timestamptz not null default now(),
    -- the account that acted, null for the system; no foreign key, so lines outlive accounts
    actor_id uuid,
    -- dotted, such as entry.confirm
    action text not null,
    target text,
    detail jsonb not null default '{}',
    constraint audit_log_action check (action ~ '^[a-z_]+(\.[a-z_]+)+$')
);

create function audit_log_refuse_change() returns trigger
    language plpgsql
    as $$
begin
    raise exception 'audit_log is append only';
end
$$;

create trigger audit_log_append_only before update or delete on audit_log
    for each row execute function audit_log_refuse_change();

create trigger audit_log_no_truncate before truncate on audit_log
    for each statement execute function audit_log_refuse_change();
