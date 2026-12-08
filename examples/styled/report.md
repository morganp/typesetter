---
title: Quarterly Engineering Report
subtitle: Delivery, reliability and what comes next
author: Platform Team
date: 8 December 2026
style: aurora
cover: true
---

# Summary

::: lead
Three services shipped, latency fell by a third, and one project slipped. This page is the short version; detail follows by team.
:::

::: cards
- **3** services shipped
- **−34%** p99 latency
- **99.97%** availability
- **1** project slipped
:::

## Highlights

:::: columns
::: column
The ingest service went live on schedule and now carries all production traffic. Search indexing moved to incremental updates, which removed the nightly rebuild window.

Billing export did not start. It was blocked by the schema review, which is now booked for January.
:::
::: column
::: {.callout kind="warning" title="Decision needed"}
Approve the January schema review slot, or billing export moves to Q2.
:::

> [!NOTE]
> Latency numbers are p99 over the final four weeks of the quarter.
:::
::::

::: {.pullquote by="Search team lead"}
Removing the nightly rebuild gave us back six hours of maintenance window a week.
:::

## Latency by service

| Service | p50 ms | p99 ms | Change |
|:--------|-------:|-------:|-------:|
| Gateway | 12 | 85 | −21% |
| Ingest | 40 | 310 | −38% |
| Search | 25 | 190 | −34% |
| Billing | n/a | n/a | not started |

## Pipeline

![Markdown to PDF, the path every report takes.](diagram.svg)

# Detail

## Ingest

The service handles `POST /v1/events` and writes to the queue. Deploys are now one command:

```bash
make deploy SERVICE=ingest ENV=production
```

1. Canary at 5% for ten minutes.
2. Automatic rollback if the error rate passes 0.5%.
3. Full rollout.

## Next quarter

- [x] Incremental indexing
- [ ] Billing export
- [ ] Schema review

The saving in compute follows $C = n \cdot t \cdot r$, where $n$ is nodes, $t$ hours and $r$ the hourly rate.
