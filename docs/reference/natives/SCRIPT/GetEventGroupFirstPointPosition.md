---
name: GetEventGroupFirstPointPosition
kind: native
category: SCRIPT
status: experimental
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

Returns the position of the first group point or a zero vector if unavailable.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: event group identifier
print(GetEventGroupFirstPointPosition(groupId))
```
