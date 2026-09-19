# twidth-probe

A small probe that figures out how wide the terminal actually is and wraps
log lines to fit, so nothing gets cut off mid-field when you pipe nginx
access logs through it.

## Why

COLUMNS lies half the time, and the tools that trust it blindly fall over
when it is empty. This one falls back to a width you pick and never panics
on a bad value.

## What it does

- reads COLUMNS, trims it, validates the number
- falls back to --fallback (default 80) when COLUMNS is unset or garbage
- --width overrides detection entirely, handy in tests and pipes
- counts ANSI escapes as zero width, so coloured lines still fit
- hard-breaks tokens longer than the width instead of overflowing
- keeps blank lines blank, so multi-line records stay readable

## Usage

```
COLUMNS=100 twidth --fallback 80 < /var/log/nginx/access.log
```

```
awk '{ print $7 }' /var/log/nginx/access.log | twidth --width 72
```

A long request line at width 40 comes out as:

```
GET /api/v1/reports/quarterly?signature
=abc123 200
```

## Caveats

- no ioctl here: the width comes from COLUMNS or the flag, not the tty
- COLUMNS values under 20 are ignored in favour of the fallback
- escapes are skipped, not rendered, so a tab still counts as one column

## Tests

```
cargo test
```
