---
name: Unnamed_13717
kind: native
category: DOOR_SYSTEM
status: experimental
confidence: probable
---

# Unnamed_13717

Tests the absolute door travel against a threshold derived from the supplied tolerance.

```lua
Unnamed_13717(doorId: int64, tolerance: number): boolean
```

## Parameters

- `doorId` (int64): Identifies the door being tested.
- `tolerance` (number): Dimensionless margin subtracted from 1. Its accepted range is unresolved. Observed values: 0.1.

## Returns

True when the absolute travel is at least 1 minus tolerance. A missing door returns false.

Nobody knows its real name yet: `Unnamed_13717` is a placeholder. An idea? Open an issue.
