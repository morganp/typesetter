---
title: Migration Plan
author: Data Team
date: 8 December 2026
---

# Why migrate

The current warehouse runs out of support in June. Query times have doubled in a year and the nightly load now overruns into the working day twice a week.

# Options

| Option | Cost per year | Migration effort | Risk |
|:-------|--------------:|:-----------------|:-----|
| Stay and extend support | 180k | None | High |
| Managed warehouse | 240k | 3 months | Medium |
| Lakehouse | 150k | 6 months | Medium |

## Recommendation

Move to the managed warehouse. It costs more but removes the operational load and can be done before support ends.

# Plan

1. Inventory every scheduled job and its owner.
2. Run both systems in parallel for four weeks.
3. Cut over team by team.

Risks are tracked in the project register. The largest is the finance close in March.
