---
name: CreatePickup
kind: native
category: OBJECT
status: stable
confidence: verified
---

# CreatePickup

Creates a pickup at a world position and returns its reference.

```lua
CreatePickup(pickupType: Hash, position: vector3, pickupFlags: integer, quantity: integer, scriptCheck: boolean, modelId: Model, pickupOption: integer, pickupValue: number, relatedEntity: Entity, pickupMode: integer): Entity
```

## Parameters

- `pickupType` (Hash): What to pick up, by its name or its hash: [pickups.md](../../pickups.md) has the 768 of them, for example "PICKUP_HEALTH_STANDARD".
- `position` (vector3): World position in metres, ordered x, y, z.
- `pickupFlags` (integer): Creation flags. The low bit is cleared before the request. Seen in the game: 10.
- `quantity` (integer): Nonnegative values enable the pickup's value setup branch. The unit depends on the pickup. Seen in the game: 1.
- `scriptCheck` (boolean): Requests a check on the calling context.
- `modelId` (Model): Model name, or its hash (GetHashKey).
- `pickupOption` (integer): Additional integer pickup setting. Zero leaves the corresponding optional branch inactive. Seen in the game: 0.
- `pickupValue` (number): Scalar stored on the new pickup. Its unit is not confirmed yet. Seen in the game: 0.
- `relatedEntity` (Entity): Optional related entity for creation, or 0 for an empty reference.
- `pickupMode` (integer): Additional integer pickup setting. Zero leaves the corresponding optional branch inactive. Seen in the game: 0.

## Returns

Pickup reference, or 0 if creation fails.

## Notes

Client only. Tried in the game on 24/12/2026: the game makes all 768 of them, and gives 0 for an unknown name. 109 have nothing to see on the ground.

## Example

```lua
-- a first aid kit two metres in front of the player
local at = GetOffsetFromEntityInWorldCoords(PlayerPedId(), vector3(0.0, 2.0, 0.0))
CreatePickup('PICKUP_HEALTH_STANDARD', at, 10, 1, false, 0, 0, 0.0, 0, 0)
```

See also: DoesPickupExist, DoesPickupObjectExist, GetPickupObject
