---
name: GetRandomVehicleSelectionKey
kind: native
category: PED
status: experimental
confidence: strong
---

# GetRandomVehicleSelectionKey

Picks a random key from a selection built for the vehicle. Returns zero if the vehicle or candidates are missing.

```lua
GetRandomVehicleSelectionKey(vehicleLive: Vehicle): Hash
```

## Parameters

- `vehicleLive` (Vehicle): Valid loaded vehicle.

## Returns

Picks a random key from a selection built for the vehicle. Returns zero if the vehicle or candidates are missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetRandomVehicleSelectionKey(vehicleLive)
```
