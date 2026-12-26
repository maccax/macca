---
name: GetEventGroupCombinedFlags
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# GetEventGroupCombinedFlags

Returns the effective group flags as a mask, taking the active context into account.

```lua
GetEventGroupCombinedFlags(groupId: uint32): uint32
```

## Parameters

- `groupId` (uint32): Event group identifier.

## Returns

The group's effective flag mask for the active context.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEventGroupCombinedFlags(0))
```
