---
name: DoesVehicleTypeMatchAnyTag
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# DoesVehicleTypeMatchAnyTag

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Tests whether any supplied tag occurs in the vehicle type's definition. An empty list yields false.

```lua
DoesVehicleTypeMatchAnyTag(vehicleTypeId: int64, tags: managed array): boolean
```

## Parameters

- `vehicleTypeId` (int64): Identifier of the vehicle type definition to search for matching tags.
- `tags` (managed array): Managed array of 32-bit tag values.

## Returns

True if any supplied tag occurs in the vehicle type's definition.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.
