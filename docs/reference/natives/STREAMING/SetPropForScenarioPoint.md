---
name: SetPropForScenarioPoint
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# SetPropForScenarioPoint

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Tries to assign an object to a scenario point link.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetPropForScenarioPoint(pointId, reserved, object, linkKey, option)
```
