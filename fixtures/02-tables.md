# Tables

## Simple aligned table

| Engine | Speed (ms) | Size (MB) | Notes |
|:-------|-----------:|:---------:|-------|
| Alpha  | 120        | 35        | Left, right, centre alignment |
| Beta   | 2400       | 300       | Slow start |
| Gamma  | 15         | 4         | **Bold** and `code` in cells |

## Wide table

| ID | Name | Description | Owner | Status | Priority | Created | Updated | Estimate | Component |
|----|------|-------------|-------|--------|----------|---------|---------|----------|-----------|
| 1001 | Authentication refactor | Replace the session middleware with token based authentication across all services | platform | In progress | High | 2026-10-01 | 2026-12-01 | 13 | auth-service |
| 1002 | Report export | Export any dashboard to a paginated document with headers and footers | reporting | Todo | Medium | 2026-10-14 | 2026-11-20 | 8 | export-worker |
| 1003 | Search indexing | Incremental indexing with backpressure and retry | search | Done | Low | 2026-09-02 | 2026-11-02 | 5 | indexer |

## Table with long cell text

| Decision | Rationale |
|----------|-----------|
| Use a single core library | A single core keeps the command line wrapper and the server wrapper thin, so that behaviour is identical whichever way a caller reaches it, and tests only need to cover one code path. |
| Pin the creation date | Embedding the current time makes output differ between runs, which breaks caching and makes golden tests noisy. |

## Many rows (page break inside table)

| # | Item | Qty | Unit price | Total |
|--:|------|----:|-----------:|------:|
| 1 | Widget A | 3 | 4.50 | 13.50 |
| 2 | Widget B | 10 | 1.25 | 12.50 |
| 3 | Widget C | 7 | 9.99 | 69.93 |
| 4 | Widget D | 1 | 120.00 | 120.00 |
| 5 | Widget E | 22 | 0.75 | 16.50 |
| 6 | Widget F | 4 | 15.00 | 60.00 |
| 7 | Widget G | 9 | 3.30 | 29.70 |
| 8 | Widget H | 2 | 48.00 | 96.00 |
| 9 | Widget I | 5 | 7.10 | 35.50 |
| 10 | Widget J | 6 | 2.20 | 13.20 |
| 11 | Widget K | 8 | 5.55 | 44.40 |
| 12 | Widget L | 12 | 1.10 | 13.20 |
| 13 | Widget M | 3 | 33.00 | 99.00 |
| 14 | Widget N | 14 | 0.99 | 13.86 |
| 15 | Widget O | 1 | 250.00 | 250.00 |
| 16 | Widget P | 2 | 19.50 | 39.00 |
| 17 | Widget Q | 30 | 0.40 | 12.00 |
| 18 | Widget R | 4 | 11.25 | 45.00 |
| 19 | Widget S | 6 | 8.00 | 48.00 |
| 20 | Widget T | 9 | 6.60 | 59.40 |
| 21 | Widget U | 3 | 4.50 | 13.50 |
| 22 | Widget V | 10 | 1.25 | 12.50 |
| 23 | Widget W | 7 | 9.99 | 69.93 |
| 24 | Widget X | 1 | 120.00 | 120.00 |
| 25 | Widget Y | 22 | 0.75 | 16.50 |
| 26 | Widget Z | 4 | 15.00 | 60.00 |
| 27 | Gadget A | 9 | 3.30 | 29.70 |
| 28 | Gadget B | 2 | 48.00 | 96.00 |
| 29 | Gadget C | 5 | 7.10 | 35.50 |
| 30 | Gadget D | 6 | 2.20 | 13.20 |
| 31 | Gadget E | 8 | 5.55 | 44.40 |
| 32 | Gadget F | 12 | 1.10 | 13.20 |
| 33 | Gadget G | 3 | 33.00 | 99.00 |
| 34 | Gadget H | 14 | 0.99 | 13.86 |
| 35 | Gadget I | 1 | 250.00 | 250.00 |
| 36 | Gadget J | 2 | 19.50 | 39.00 |
| 37 | Gadget K | 30 | 0.40 | 12.00 |
| 38 | Gadget L | 4 | 11.25 | 45.00 |
| 39 | Gadget M | 6 | 8.00 | 48.00 |
| 40 | Gadget N | 9 | 6.60 | 59.40 |
| 41 | Gadget O | 3 | 4.50 | 13.50 |
| 42 | Gadget P | 10 | 1.25 | 12.50 |
| 43 | Gadget Q | 7 | 9.99 | 69.93 |
| 44 | Gadget R | 1 | 120.00 | 120.00 |
| 45 | Gadget S | 22 | 0.75 | 16.50 |
| 46 | Gadget T | 4 | 15.00 | 60.00 |
| 47 | Gadget U | 9 | 3.30 | 29.70 |
| 48 | Gadget V | 2 | 48.00 | 96.00 |
| 49 | Gadget W | 5 | 7.10 | 35.50 |
| 50 | Gadget X | 6 | 2.20 | 13.20 |
