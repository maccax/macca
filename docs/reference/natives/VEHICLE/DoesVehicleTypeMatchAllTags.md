---
name: DoesVehicleTypeMatchAllTags
kind: native
category: VEHICLE
status: experimental
confidence: guess
---

# DoesVehicleTypeMatchAllTags

Tests whether the vehicle type includes every requested tag. An empty list succeeds for a valid type.

```lua
DoesVehicleTypeMatchAllTags(vehicleTypeId: int64, requiredTags: input buffer): boolean
```

## Parameters

- `vehicleTypeId` (int64): Identifies the selected vehicle type. Eight-byte input. Its encoding is not known yet.
- `requiredTags` (input buffer): List of requested tag identifiers. A valid vehicle type passes an empty list. The list needs a verified native descriptor.

## Returns

Boolean result of the test.

## Notes

Wait for a verified binding before invoking it.
