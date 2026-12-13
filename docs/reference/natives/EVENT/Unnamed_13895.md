---
name: Unnamed_13895
kind: native
category: EVENT
status: experimental
confidence: probable
---

# Unnamed_13895

Requests a deadline for an identifier by adding the duration to the current timer. A conflicting existing entry can make the request fail. Observed intervals suggest milliseconds.

```lua
Unnamed_13895(entryId: integer, duration: integer): boolean
```

## Parameters

- `entryId` (integer): Identifier of the registry entry.
- `duration` (integer): Interval added to the current timer. Observed values (60000, 120000, 240000, 30000, 300000, 180000).

## Returns

Boolean.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_13895` is a placeholder. An idea? Open an issue.
