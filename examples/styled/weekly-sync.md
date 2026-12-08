---
title: Weekly Engineering Sync
subtitle: Status, agreed request flow and latency numbers
author: "Ana, Raj, Kim"
date: 8 December 2026
style: aurora
---

::: lead
Ingest is live, the search index is 70 percent done but blocked on a schema review, and billing export has not started. Two actions came out of the meeting.
:::

::: cards
- **1 of 3** workstreams shipped
- **70%** search index progress
- **310 ms** worst p99 (ingest)
:::

## Status

:::: columns
::: column
| Workstream | State |
|:--|:--|
| Ingest service | Done, deployed Tuesday |
| Search index | 70 percent |
| Billing export | Not started |
:::
::: column
::: {.callout kind="warning" title="Blocked: schema review"}
The search index cannot move past 70 percent until the schema review is complete. Raj is chasing it.
:::
:::
::::

## Agreed request flow

The team agreed on this path for a request, from client through to search.

```dot
digraph {
  rankdir=LR;
  bgcolor="transparent";
  node [shape=box, style="rounded,filled", fillcolor="#f1eaf7", color="#6b3fa0", fontname="Helvetica", fontsize=11, margin="0.18,0.10"];
  edge [color="#555555", arrowsize=0.7];
  client -> gateway -> ingest -> queue -> indexer -> search;
}
```

## Latency

| Service | p50 (ms) | p99 (ms) |
|:--|--:|--:|
| gateway | 12 | 85 |
| ingest | 40 | 310 |
| search | 25 | 190 |

Ingest is the slowest hop at both the median and the tail.

## Actions

- [ ] **Raj** to chase the schema review.
- [ ] **Kim** to draft the billing export plan.
