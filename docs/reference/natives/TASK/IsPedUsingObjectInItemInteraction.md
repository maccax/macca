---
name: IsPedUsingObjectInItemInteraction
kind: native
category: TASK
status: stable
confidence: strong
---

# IsPedUsingObjectInItemInteraction

Checks whether the character's item interaction uses the specified object.

```lua
IsPedUsingObjectInItemInteraction(ped: Ped, object: Entity): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.
- `object` (Entity): World object to check.

## Returns

True if the character's item interaction uses the specified object.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- crate: an object of your script
print(IsPedUsingObjectInItemInteraction(PlayerPedId(), crate))
```
