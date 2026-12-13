---
name: RemoveNavmeshBlockingObject
kind: native
category: PATH
status: experimental
confidence: guess
---

# RemoveNavmeshBlockingObject

Removes a navigation obstacle through a mutable handle slot.

```lua
RemoveNavmeshBlockingObject(obstacleSlot: in/out integer): void
```

## Parameters

- `obstacleSlot` (in/out integer): Writable variable holding a navigation obstacle handle on entry.

## Returns

No direct return value.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```

See also: AddNavmeshBlockingObject, DoesNavmeshBlockingObjectExist, UpdateNavmeshBlockingObject
