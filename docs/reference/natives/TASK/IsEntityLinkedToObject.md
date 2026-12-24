---
name: IsEntityLinkedToObject
kind: native
category: TASK
status: stable
confidence: verified
---

# IsEntityLinkedToObject

Checks whether the target is in the supported object's direct link list.

```lua
IsEntityLinkedToObject(linkOwner: Entity, target: Entity): boolean
```

## Parameters

- `linkOwner` (Entity): Entity whose links are being queried or changed.
- `target` (Entity): Live target entity.

## Returns

Checks whether the target is in the supported object's direct link list.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local function isLinked(object, entity)
    return IsEntityLinkedToObject(object, entity)
end
```
