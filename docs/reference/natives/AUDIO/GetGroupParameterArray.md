---
name: GetGroupParameterArray
kind: native
category: AUDIO
status: stable
confidence: strong
---

# GetGroupParameterArray

Reads a group parameter as a managed array. Returns a null reference for a missing or empty entry or an unavailable context.

```lua
GetGroupParameterArray(groupKey: integer, entryKey: integer): int64
```

## Parameters

- `groupKey` (integer): Parameter group key.
- `entryKey` (integer): Entry key within the group.

## Returns

A managed array reference, null for a missing or empty entry or unavailable context.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetGroupParameterArray(0, 0))
```
