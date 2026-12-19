---
name: GetEventGroupEntryPointPosition
kind: native
category: UNKNOWN
status: stable
confidence: verified
---

# GetEventGroupEntryPointPosition

Returns the selected group entry point position, falling back to its stored position or a zero vector.

```lua
GetEventGroupEntryPointPosition(entryKey: integer, pointIndex: integer): vector3
```

## Parameters

- `entryKey` (integer): Key of the entry found in the group.
- `pointIndex` (integer): Zero-based point index.

## Returns

A structured 16-byte result.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEventGroupEntryPointPosition(0, 0))
```
