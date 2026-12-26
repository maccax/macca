---
name: Unnamed_15242
kind: native
category: TASK
status: experimental
confidence: probable
---

# Unnamed_15242

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Updates a stored task selector before submitting a task built from caller-owned data.

```lua
Unnamed_15242(pedRef: bytes[16], taskData: pointer, selector: integer, enabled: boolean): boolean
```

## Parameters

- `pedRef` (bytes[16]): Packed record. The field layout is not confirmed yet.
- `taskData` (pointer): Caller-owned storage with the required layout and lifetime.
- `selector` (integer): 32-bit integer. Its domain is not confirmed yet. Seen in the game: 1.
- `enabled` (boolean): Selects the state to apply, true or false. Seen in the game: 0.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

A typed binding with caller-owned storage is required.

Nobody knows its real name yet: `Unnamed_15242` is a placeholder. An idea? Open an issue.
