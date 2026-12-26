---
name: Unnamed_14961
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# Unnamed_14961

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up a code in vehicle-type data and returns an unsigned result. The additional input format is not known yet.

```lua
Unnamed_14961(recordId: uint32, baseHash: Hash, modListAddress: int64): uint32
```

## Parameters

- `recordId` (uint32): Record id.
- `baseHash` (Hash): Base hash.
- `modListAddress` (int64): Mod list address.

## Returns

Unsigned integer. Looks up a code in vehicle-type data and returns an unsigned result.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call. Signature revised on 18/12/2026 from the reverse study; the description may predate it.

See also: ClearAmbientVehicleDensityLimit, ClearParkedVehicleDensityLimit

Nobody knows its real name yet: `Unnamed_14961` is a placeholder. An idea? Open an issue.
