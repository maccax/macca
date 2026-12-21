---
name: DoesObjectExist
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# DoesObjectExist

Checks whether the handle resolves to a live world object.

```lua
DoesObjectExist(object: Entity): boolean
```

## Parameters

- `object` (Entity): World object to check.

## Returns

Checks whether the handle resolves to a live world object.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesObjectExist(PlayerPedId()))
```
