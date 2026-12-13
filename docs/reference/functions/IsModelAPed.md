---
name: IsModelAPed
kind: function
category: STREAMING
status: stable
confidence: verified
---

# IsModelAPed

Checks membership in the ped catalogue.

```lua
IsModelAPed(model: Hash): boolean
```

## Parameters

- `model` (Hash): Model name or signed/unsigned 32-bit hash from the appropriate catalogue.

## Returns

true if the model is a catalogue ped.

## Notes

Client only.

## Example

```lua
local m = GetModelCatalog("peds")[1]
if m then print(IsModelAPed(m.hash)) end
```

See also: IsModelAVehicle, GetModelCatalog
