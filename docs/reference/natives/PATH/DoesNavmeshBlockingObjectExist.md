---
name: DoesNavmeshBlockingObjectExist
kind: native
category: PATH
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesNavmeshBlockingObjectExist(0))
```

See also: AddNavmeshBlockingObject, RemoveNavmeshBlockingObject, UpdateNavmeshBlockingObject
