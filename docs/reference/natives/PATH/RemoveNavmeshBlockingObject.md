---
name: RemoveNavmeshBlockingObject
kind: native
category: PATH
status: experimental
confidence: verified
---

# RemoveNavmeshBlockingObject

Removes a navigation obstacle through a mutable handle slot.

```lua
RemoveNavmeshBlockingObject(obstacleSlot: Entity): void
```

## Parameters

- `obstacleSlot` (Entity): Variable holding a navigation obstacle handle on entry.

## Returns

No direct return value.

## Notes

Client only.

See also: AddNavmeshBlockingObject, DoesNavmeshBlockingObjectExist, UpdateNavmeshBlockingObject
