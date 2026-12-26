---
name: RemoveGroupParameter
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# RemoveGroupParameter

Removes the keyed parameter from its group and may also discard the group when empty.

```lua
RemoveGroupParameter(groupCode: uint32, entryCode: uint32): void
```

## Parameters

- `groupCode` (uint32): Code used to identify the group.
- `entryCode` (uint32): Key of the entry in the selected collection.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveGroupParameter(0, 0)
```
