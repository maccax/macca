---
name: Unnamed_14997
kind: native
category: NETWORK
status: experimental
confidence: probable
---

# Unnamed_14997

Writes a 32-bit result through the second argument while reporting a status byte.

```lua
Unnamed_14997(selector: integer, result: output pointer): boolean
```

## Parameters

- `selector` (integer): 32-bit integer. Its domain is unconfirmed. Observed: 0.
- `result` (output pointer): Writable caller-owned storage. Its layout must match the operation.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

A typed binding with caller-owned storage is required.

Nobody knows its real name yet: `Unnamed_14997` is a placeholder. An idea? Open an issue.
