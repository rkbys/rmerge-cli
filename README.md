# rmerge-cli

Merge overlapping numeric ranges from a text file. Ranges may be single values
or `start-end` pairs, one per line; blank lines and `#` comments are ignored.
Handy for collapsing port ranges pulled out of ssh configs or firewall notes.

## Quick start

```
cargo run -- --in ranges.txt --summary
```

Sample input:

```
# ssh tunnel ports
2200-2210
2205-2220
3000
3000-3001
```

Sample output:

```
2200-2220
3000-3001
```

## Flags

| Flag | Value | Default | Notes |
| --- | --- | --- | --- |
| `--in` | path | required | input file, one range per line |
| `--out` | path | stdout | write merged ranges to a file |
| `--summary` | none | off | print counts to stderr |
| `-h`, `--help` | none | off | print usage and exit |

## Rules

- `42` is treated as `42-42`.
- `10-20` covers both ends.
- Overlapping and touching ranges are merged.
- Negative numbers are rejected; ranges are non-negative integers.
- Bad input stops the run with the line number in the error.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | ranges merged |
| 1 | unreadable input or parse error |
| 2 | bad command line |

## Tests

```
cargo test
```

The crate uses only the Rust standard library.
