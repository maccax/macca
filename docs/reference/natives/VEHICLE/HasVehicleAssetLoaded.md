---
name: HasVehicleAssetLoaded
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# HasVehicleAssetLoaded

Checks whether the requested vehicle asset is loaded.

```lua
HasVehicleAssetLoaded(modelId: Model): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

true if the requested vehicle asset is loaded, otherwise false.

## Notes

Client only. Requires the owning script VM and access to VM calls. Look up the request from its owning script. A missing request gives false. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasVehicleAssetLoaded(0))
```
