---
name: Unnamed_15354
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# Unnamed_15354

Returns the centre of a record's bounding sphere or a zero vector. The switch bypasses an additional record check.

```lua
Unnamed_15354(recordId: uint32, bypassCheck: boolean): vector3
```

## Parameters

- `recordId` (uint32): Identifier of the record to resolve.
- `bypassCheck` (boolean): True skips the additional check. Observed literals include 1, 0.

## Returns

Sphere centre, or the zero vector if the record or check fails.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_15354` is a placeholder. An idea? Open an issue.
