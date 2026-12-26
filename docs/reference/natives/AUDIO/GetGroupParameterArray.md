---
name: GetGroupParameterArray
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# GetGroupParameterArray

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads a group parameter as a managed array. Returns a null reference for a missing or empty entry or an unavailable context.

```lua
GetGroupParameterArray(groupKey: integer, entryKey: integer): int64
```

## Parameters

- `groupKey` (integer): Parameter group key.
- `entryKey` (integer): Entry key within the group.

## Returns

Reads a group parameter as a managed array. Returns a null reference for a missing or empty entry or an unavailable context.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetGroupParameterArray(groupKey, entryKey)
```
