---
name: Unnamed_14779
kind: native
category: PED
status: experimental
confidence: probable
---

# Unnamed_14779

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Updates selected ped components using caller-supplied data, then marks their state for refresh.

```lua
Unnamed_14779(ped: Ped, relatedData: pointer, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped whose component is accessed.
- `relatedData` (pointer): Caller-owned storage with the required layout and lifetime.
- `enabled` (boolean): Selects the state to apply, true or false. Seen in the game: 0.

## Returns

No return value.

## Notes

A typed binding with caller-owned storage is required.

Nobody knows its real name yet: `Unnamed_14779` is a placeholder. An idea? Open an issue.
