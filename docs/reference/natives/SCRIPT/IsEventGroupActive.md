---
name: IsEventGroupActive
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# IsEventGroupActive

Checks whether the event group is active in the manager.

```lua
IsEventGroupActive(groupId: uint32): boolean
```

## Parameters

- `groupId` (uint32): Event group identifier.

## Returns

Checks whether the event group is active in the manager.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: event group identifier
print(IsEventGroupActive(groupId))
```
