---
name: IsGroupReferenceValid
kind: native
category: PED
status: stable
confidence: strong
---

# IsGroupReferenceValid

Checks whether the handle still resolves to an existing group.

```lua
IsGroupReferenceValid(group: Entity): boolean
```

## Parameters

- `group` (Entity): Game-issued group handle.

## Returns

True if the handle still identifies an existing group.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- group: the handle of a group
print(IsGroupReferenceValid(group))
```
