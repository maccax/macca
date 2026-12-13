---
name: Unnamed_15070
kind: native
category: GRAPHICS
status: experimental
confidence: probable
---

# Unnamed_15070

Copies a small structured value into the selected graphics record when it can be resolved.

```lua
Unnamed_15070(entryId: integer, selector: integer, source: pointer): boolean
```

## Parameters

- `entryId` (integer): Identifier of the entry to release.
- `selector` (integer): 32-bit integer. Its domain is unconfirmed. Observed: 1.
- `source` (pointer): Caller-owned storage with the required layout and lifetime.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

A typed binding with caller-owned storage is required.

Nobody knows its real name yet: `Unnamed_15070` is a placeholder. An idea? Open an issue.
