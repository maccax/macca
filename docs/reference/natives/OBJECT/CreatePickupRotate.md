---
name: CreatePickupRotate
kind: native
category: OBJECT
status: stable
confidence: strong
---

# CreatePickupRotate

Creates a rotated pickup and returns its handle.

```lua
CreatePickupRotate(pickupType: Hash, position: vector3, rotation: vector3, pickupFlags: integer, quantity: integer, rotationOrder: integer, scriptCheck: boolean, modelId: Model, pickupOption: integer, pickupValue: number, relatedEntity: Entity, pickupMode: integer): Entity
```

## Parameters

- `pickupType` (Hash): Registered pickup type.
- `position` (vector3): World position.
- `rotation` (vector3): Rotation around x, y and z, in degrees.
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

The handle of the rotated pickup.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local place = GetEntityCoords(PlayerPedId())
print(CreatePickupRotate(pickupType, place, vector3(0.0, 0.0, 90.0), 0, 1, 2, true, modelId, 0, 0.0, 0, 0))
```
