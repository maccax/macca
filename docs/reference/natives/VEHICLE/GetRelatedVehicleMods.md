---
name: GetRelatedVehicleMods
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# GetRelatedVehicleMods

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up mod keys related to the supplied definition and fills the managed array.

```lua
GetRelatedVehicleMods(modHash: Hash, relatedMods: int64): (boolean, int64)
```

## Parameters

- `modHash` (Hash): Vehicle mod key to look up.
- `relatedMods` (int64): Writable reference to a managed array of mod keys.

## Returns

- `result` (boolean): Not described yet.
- `relatedMods` (int64): Not described yet.

## Notes

Experimental client call.

See also: GetVehicleDoorAngleRatio, GetVehicleDoorLockStatus
