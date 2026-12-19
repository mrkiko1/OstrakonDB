# ostrakon-index

The compiled index: every published entry in one file that can be mapped into memory and searched without a database. The server answers lookups from it, and every snapshot bundle carries it as `index.ostidx`. Apache-2.0.

## Keys

| Kind | Key (32 bytes) |
| --- | --- |
| domain | SHA-256 of `domain:` followed by the normalized name |
| url | SHA-256 of `url:` followed by the normalized `host/path` |
| image | SHA-256 of the file |

Normalize before hashing. A domain is lowercase ASCII with international labels in punycode (UTS #46) and no trailing dot. Look up the host, then each parent down to the registrable domain of the Public Suffix List. A link is `host[:port]/path` with no scheme, login or fragment, unreserved escapes decoded and the rest in upper case. Look it up with its query first (tracking parameters removed, the rest sorted) and then without, then look up its host as a domain.

## Layout, version 1

All numbers are little endian. The parts follow each other with no padding.

### Header, 64 bytes

| Offset | Size | Holds |
| --- | --- | --- |
| 0 | 8 | `OSTRKIDX` |
| 8 | 2 | version, 1 |
| 10 | 2 | zero |
| 12 | 4 | records, `n` |
| 16 | 4 | records with a dHash, `h` |
| 20 | 4 | Bloom filter probes, `k` |
| 24 | 8 | Bloom filter size in bytes, `b` |
| 32 | 8 | the feed number the file is current to |
| 40 | 4 | domains |
| 44 | 4 | links |
| 48 | 4 | images |
| 52 | 12 | zero |

### Bloom filter, `b` bytes

With `m = b * 8` bits, `first` the little endian number in key bytes 0 to 7 and `step` the one in bytes 8 to 15 with its lowest bit set, probe `i` below `k` is bit `(first + i * step) mod m`, in 64 bit wrapping arithmetic before the modulus. Bit `p` is bit `p mod 8` of byte `p / 8`. If any probed bit is 0, the key is not listed.

### Records, `n` times 72 bytes, sorted by key

| Offset | Size | Holds |
| --- | --- | --- |
| 0 | 32 | key |
| 32 | 16 | entry id |
| 48 | 8 | dHash, 0 when there is none |
| 56 | 4 | first seen, days since 1970-01-01, signed |
| 60 | 4 | last seen, the same |
| 64 | 4 | expires, the same |
| 68 | 1 | kind: 0 domain, 1 url, 2 image |
| 69 | 1 | category: 0 casino, 1 crypto, 2 gift-phishing, 3 qr-login, 4 fake-staff, 5 investment, 6 job-offer, 7 adult-bait, 8 malware, 9 spam |
| 70 | 1 | tier: 0 confirmed, 1 verified |
| 71 | 1 | bit 0 set when there is a dHash |

New categories are added at the end. Binary search the records by key.

### Multi-index hashing, 4 tables

Table `t` indexes chunk `t` of each dHash, `(dhash >> (16 * t)) & 0xffff`. It is 65,537 offsets of 4 bytes, then `h` record numbers of 4 bytes. The records whose chunk is `v` are the numbers from position `offset[v]` up to `offset[v + 1]`.

To find every hash within `d` bits of a query: for each table, take every value within `d / 4` bits (integer division) of the query's chunk, read those records, and keep the ones whose whole dHash is within `d` bits. Two hashes within `d` bits always have one chunk within `d / 4`.

## Reading it safely

Check the magic, the version, and that the file's length is exactly `64 + b + 72n + 4 * (4 * 65537 + 4h)` before reading anything else. Refuse a version you do not know.
