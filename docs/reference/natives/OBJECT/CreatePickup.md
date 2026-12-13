---
name: CreatePickup
kind: native
category: OBJECT
status: experimental
confidence: guess
---

# CreatePickup

Creates a pickup at a world position and returns its reference.

```lua
CreatePickup(pickupType: Hash, position: vector3, pickupFlags: integer, quantity: integer, scriptCheck: boolean, modelId: int64, pickupOption: integer, pickupValue: number, relatedEntity: Entity, pickupMode: integer): Pickup
```

## Parameters

- `pickupType` (Hash): 32-bit pickup definition identifier.
- `position` (vector3): World position in metres, ordered x, y, z.
- `pickupFlags` (integer): Creation flags. The low bit is cleared before the request. Observed values (10).
- `quantity` (integer): Nonnegative values enable the pickup’s value setup branch. The unit depends on the pickup. Observed values (1).
- `scriptCheck` (boolean): True requires an additional check on the current script context. Observed values (0).
- `modelId` (int64): 64-bit model identifier. For substitutions, supply the original and replacement in that order.
- `pickupOption` (integer): Additional integer pickup setting. Zero leaves the corresponding optional branch inactive. Observed values (0).
- `pickupValue` (number): Scalar stored on the new pickup. Its unit remains unconfirmed. Observed values (0).
- `relatedEntity` (Entity): Optional related entity for creation, or 0 for an empty reference.
- `pickupMode` (integer): Additional integer pickup setting. Zero leaves the corresponding optional branch inactive. Observed values (0).

## Returns

Pickup reference, or 0 if creation fails.

## Notes

Experimental client call.

See also: DoesPickupExist, DoesPickupObjectExist, GetPickupObject
