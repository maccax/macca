---
name: GetDisplayNameFromVehicleModel
kind: function
category: VEHICLE
status: stable
confidence: verified
---

# GetDisplayNameFromVehicleModel

Gives the name of a vehicle model, ready to show.

```lua
GetDisplayNameFromVehicleModel(model: Hash): string
```

## Parameters

- `model` (Hash): Model name or hash.

## Returns

Its name, or CARNOTFOUND.

## Notes

Client only. The name is the readable one straight away: GetLabelText gives it back unchanged. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
print(GetLabelText(GetDisplayNameFromVehicleModel(GetEntityModel(vehicle))))
```

See also: GetLabelText, GetModelCatalog
