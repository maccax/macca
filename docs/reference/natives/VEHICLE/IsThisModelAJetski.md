---
name: IsThisModelAJetski
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# IsThisModelAJetski

Checks whether the model is a personal watercraft.

```lua
IsThisModelAJetski(modelId: Model): boolean
```

## Parameters

- `modelId` (Model): Vehicle model ID.

## Returns

True if the model represents a personal watercraft.

## Notes

Client only. Checked in game on 26/12/2026, on the 327 vehicles: azure, seashark and sedna. IsThisModelABoat answers true for them too: ask this one first.

## Example

```lua
print(IsThisModelAJetski('seashark')) -- true
```

See also: IsThisModelABoat, GetVehicleClass
