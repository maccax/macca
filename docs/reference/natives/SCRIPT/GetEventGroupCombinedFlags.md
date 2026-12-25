---
name: GetEventGroupCombinedFlags
kind: native
category: SCRIPT
status: experimental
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

Returns the effective group flags as a mask, taking the active context into account.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: event group identifier
print(GetEventGroupCombinedFlags(groupId))
```
