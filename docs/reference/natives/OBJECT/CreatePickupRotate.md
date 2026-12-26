---
name: CreatePickupRotate
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# CreatePickupRotate

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Creates a rotated pickup and returns its handle.

```lua
CreatePickupRotate(pickupType: Hash, position: vector3, rotation: vector3, pickupFlags: integer, quantity: integer, rotationOrder: integer, scriptCheck: boolean, modelId: Model, pickupOption: integer, pickupValue: number, relatedEntity: Entity, pickupMode: integer): Entity
```

## Parameters

- `pickupType` (Hash): Registered pickup type.
- `position` (vector3): World position.
- `rotation` (vector3): Three rotation angles in radians.
- `pickupFlags` (integer): Pickup creation flags.
- `quantity` (integer): Amount for this pickup.
- `rotationOrder` (integer): Rotation order from 0 through 5.
- `scriptCheck` (boolean): Enables the creation context check.
- `modelId` (Model): Associated model identifier.
- `pickupOption` (integer): Integer creation option to verify.
- `pickupValue` (number): Floating-point value stored on the pickup.
- `relatedEntity` (Entity): Related entity or null handle.
- `pickupMode` (integer): Creation mode to verify.

## Returns

Creates a rotated pickup and returns its handle.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
CreatePickupRotate(pickupType, position, rotation, pickupFlags, quantity, rotationOrder, scriptCheck, modelId, pickupOption, pickupValue, relatedEntity, pickupMode)
```
