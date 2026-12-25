---
name: RemoveGroupParameter
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# RemoveGroupParameter

Removes a parameter from a group of sounds.

```lua
RemoveGroupParameter(groupCode: uint32, entryCode: uint32): void
```

## Parameters

- `groupCode` (uint32): The group.
- `entryCode` (uint32): The parameter of the group.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupCode: the group
-- entryCode: the parameter of the group
RemoveGroupParameter(groupCode, entryCode)
```
