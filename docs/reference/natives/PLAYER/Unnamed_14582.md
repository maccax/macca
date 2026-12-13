---
name: Unnamed_14582
kind: native
category: PLAYER
status: experimental
confidence: guess
---

# Unnamed_14582

Applies a switch for one of three recognized codes. Code zero clears the effective switch. A third input at the call sites is ignored.

```lua
Unnamed_14582(code: integer, enabled: boolean, unused: integer): void
```

## Parameters

- `code` (integer): Signed 32-bit integer in position 1. Its exact role is unresolved. Observed values (0).
- `enabled` (boolean): Switch passed to the operation. Observed values (0, 1).
- `unused` (integer): Callers supply this position. The adapter ignores its value. Observed values (0xFFFFFFFF).

## Returns

No return value.

## Notes

Experimental client call.

See also: StopPlayerSwitch

Nobody knows its real name yet: `Unnamed_14582` is a placeholder. An idea? Open an issue.
