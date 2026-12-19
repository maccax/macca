---
name: GetVehicleModItemPairs
kind: native
category: ITEMDATABASE
status: experimental
confidence: strong
---

# GetVehicleModItemPairs

Looks up pairs associated with a vehicle mod and builds a managed array. Returns true for a nonempty result.

```lua
GetVehicleModItemPairs(modHash: Hash): (boolean, int64)
```

## Parameters

- `modHash` (Hash): Vehicle mod key.

## Returns

- `result` (boolean): result
- `pairs` (int64): pairs

## Notes

Experimental client call.
