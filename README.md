# redis-lane

Scan a Redis instance by key patterns and report key count, total memory usage, and average key size.

## Build

```sh
cargo build --release
```

## Usage

```sh
redis-lane --url <REDIS_URL> --pattern <PATTERN> [--pattern <PATTERN> ...] [OPTIONS]
```

### Parameters

| Flag | Short | Default | Description |
|------|-------|---------|-------------|
| `--url` | | required | Redis connection URL |
| `--pattern` | `-p` | required | Key pattern (glob-style). Repeat to scan multiple patterns. |
| `--scan-batch-size` | | `1000` | Number of keys requested per `SCAN` call |
| `--memory-usage-samples` | | `5` | Sampling depth passed to `MEMORY USAGE` |

### Examples

Scan a single pattern:
```sh
redis-lane --url redis://localhost:6379 -p "session:*"
```

Scan multiple patterns:
```sh
redis-lane --url redis://localhost:6379 \
  -p "session:*" \
  -p "cache:*" \
  -p "queue:jobs:*"
```

With a password:
```sh
redis-lane --url redis://:password@localhost:6379 -p "user:*"
```

With custom scan settings:
```sh
redis-lane --url redis://localhost:6379 -p "session:*" \
  --scan-batch-size 500 \
  --memory-usage-samples 10
```

## Example output

While scanning, a live progress line is shown per pattern:

```
⠹ Scanning session:*: keys: 4500  total: 11.48 MB  avg: 2.61 KB
```

After all patterns are scanned, a summary table is printed:

```
+----------------+-------+------------+----------+
| Pattern        | Keys  | Total size | Avg size |
+----------------+-------+------------+----------+
| session:*      | 12048 | 29.80 MB   | 2.53 KB  |
| cache:*        |  3210 | 6.25 MB    | 1.99 KB  |
| queue:jobs:*   |    87 | 43.50 KB   | 512 B    |
+----------------+-------+------------+----------+
```

## Notes

- Uses Redis `SCAN` — non-blocking, safe to run against production.
- Memory figures come from `MEMORY USAGE` with the configured number of samples. Higher `--memory-usage-samples` gives more accurate results at the cost of speed.
- `--scan-batch-size` is a hint to Redis; actual batch sizes may vary.
