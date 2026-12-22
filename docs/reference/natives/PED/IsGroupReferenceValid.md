---
name: IsGroupReferenceValid
kind: native
category: PED
status: experimental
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

Checks whether the handle still resolves to an existing group.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
IsGroupReferenceValid(group)
```
