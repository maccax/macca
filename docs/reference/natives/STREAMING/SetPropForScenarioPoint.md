---
name: SetPropForScenarioPoint
kind: native
category: STREAMING
status: stable
confidence: strong
---

# SetPropForScenarioPoint

Tries to assign an object to a scenario point link.

```lua
SetPropForScenarioPoint(pointId: int64, reserved: int64, object: Entity, linkKey: uint32, option: boolean): boolean
```

## Parameters

- `pointId` (int64): Full scenario point ID.
- `reserved` (int64): Unused slot, leave at zero.
- `object` (Entity): Handle of an existing object.
- `linkKey` (uint32): Key for the link to create.
- `option` (boolean): Option with an unknown effect.

## Returns

True if the object was assigned to the scenario point link.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- crate: an object of your script
print(SetPropForScenarioPoint(0, 0, crate, 0, true))
```
