---
name: GetEventGroupFirstPointPosition
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# GetEventGroupFirstPointPosition

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
