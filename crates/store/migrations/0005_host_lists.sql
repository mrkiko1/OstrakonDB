-- Hosts the intake rules treat specially. Admins add more in the console.

-- Never listed, nor anything under them, as a domain or a link.
create table never_list (
    domain text primary key,
    reason text not null,
    added_by uuid references accounts on delete set null,
    added_at timestamptz not null default now()
);

-- Hosts many people publish under: listed by link, never as a whole domain, even when a never-list
-- domain covers them. Private suffixes on the Public Suffix List (github.io and the like) need no
-- row, since the list already makes each user's name its own registrable domain.
create table shared_hosts (
    host text primary key,
    reason text not null,
    added_by uuid references accounts on delete set null,
    added_at timestamptz not null default now()
);

insert into never_list (domain, reason) values
    ('discord.com', 'Discord'),
    ('discord.gg', 'Discord invites'),
    ('discord.gift', 'Discord gifts'),
    ('discord.new', 'Discord'),
    ('discord.media', 'Discord'),
    ('discordapp.com', 'Discord'),
    ('discordapp.net', 'Discord'),
    ('discordstatus.com', 'Discord'),
    ('google.com', 'Google'),
    ('youtube.com', 'YouTube'),
    ('steamcommunity.com', 'Steam'),
    ('steampowered.com', 'Steam'),
    ('microsoft.com', 'Microsoft'),
    ('apple.com', 'Apple'),
    ('cloudflare.com', 'Cloudflare'),
    ('keroku.dev', 'Keroku'),
    ('ostrakondb.com', 'OstrakonDB');

insert into shared_hosts (host, reason) values
    ('sites.google.com', 'Google Sites'),
    ('docs.google.com', 'Google Docs and Forms'),
    ('drive.google.com', 'Google Drive'),
    ('forms.gle', 'Google Forms links'),
    ('github.com', 'GitHub repositories'),
    ('gist.github.com', 'GitHub gists'),
    ('gitlab.com', 'GitLab repositories'),
    ('dropbox.com', 'Dropbox'),
    ('mediafire.com', 'MediaFire'),
    ('mega.nz', 'MEGA'),
    ('linktr.ee', 'Linktree'),
    ('bit.ly', 'Link shortener'),
    ('tinyurl.com', 'Link shortener'),
    ('t.co', 'Link shortener'),
    ('telegra.ph', 'Telegraph pages'),
    ('notion.site', 'Notion pages');
