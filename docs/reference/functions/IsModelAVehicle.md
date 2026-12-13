---
name: IsModelAVehicle
kind: function
category: STREAMING
status: stable
confidence: verified
---

# IsModelAVehicle

Checks membership in the vehicle catalogue.

```lua
IsModelAVehicle(model: Hash): boolean
```

## Parameters

- `model` (Hash): Model name or signed/unsigned 32-bit hash from the appropriate catalogue.

## Returns

true if the model is a catalogue vehicle.

## Notes

Client only.

## Example

```lua
print(IsModelAVehicle("akane"))
```

See also: IsModelAPed, GetModelCatalog
