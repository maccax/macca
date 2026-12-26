---
name: GetEventGroupFirstPointPosition
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# GetEventGroupFirstPointPosition

Returns the position of the first group point or a zero vector if unavailable.

```lua
GetEventGroupFirstPointPosition(groupId: uint32): vector3
```

## Parameters

- `groupId` (uint32): Event group identifier.

## Returns

The first group point's position, or the zero vector if unavailable.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEventGroupFirstPointPosition(0))
```
