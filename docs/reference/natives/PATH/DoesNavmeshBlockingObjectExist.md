---
name: DoesNavmeshBlockingObjectExist
kind: native
category: PATH
status: experimental
confidence: strong
---

# DoesNavmeshBlockingObjectExist

Checks whether a navigation blocking object still exists.

```lua
DoesNavmeshBlockingObjectExist(obstacle: integer): boolean
```

## Parameters

- `obstacle` (integer): Handle returned for a navigation blocking object.

## Returns

True if a navigation blocking object still exists, otherwise false.

## Notes

Client only.

See also: AddNavmeshBlockingObject, RemoveNavmeshBlockingObject, UpdateNavmeshBlockingObject
