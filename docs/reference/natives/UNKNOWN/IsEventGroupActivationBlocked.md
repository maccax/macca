---
name: IsEventGroupActivationBlocked
kind: native
category: UNKNOWN
status: experimental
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

Checks whether the record blocks activation. Also returns false for a missing group.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: event group identifier
print(IsEventGroupActivationBlocked(groupId))
```
