---
name: IsEventGroupActivationBlocked
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# IsEventGroupActivationBlocked

Checks whether the record blocks activation. Also returns false for a missing group.

```lua
IsEventGroupActivationBlocked(groupId: uint32): boolean
```

## Parameters

- `groupId` (uint32): Event group identifier.

## Returns

True if the record blocks activation, false if the group is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEventGroupActivationBlocked(0))
```
