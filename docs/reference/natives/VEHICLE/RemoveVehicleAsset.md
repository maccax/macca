---
name: RemoveVehicleAsset
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# RemoveVehicleAsset

Releases a requested vehicle asset.

```lua
RemoveVehicleAsset(modelId: Model): void
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

No return value.

## Notes

Client only. Requires the owning script VM and access to VM calls. Release the request in the same script that acquired the vehicle asset. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Another resource that asked for it keeps it. Macca releases what you got from it when your resource stops.

## Example

```lua
RemoveVehicleAsset(0)
```
