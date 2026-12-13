---
name: GetModelCatalog
kind: function
category: STREAMING
status: stable
confidence: verified
---

# GetModelCatalog

Lists the models in one catalogue, including entries whose model name is unknown.

```lua
GetModelCatalog(kind: string): ModelEntry[]
```

## Parameters

- `kind` (string): Catalogue name: vehicles, peds or weapons. Singular forms also work, ignoring ASCII case.

## Returns

Array starting at 1. Each entry has hash (signed 32-bit), model (name), label (French display name) and category (string). Model and label can be empty.

## Notes

Client and server. An unknown catalogue name raises a Lua error. Use hash when the model name is empty.

## Example

```lua
for _, entry in ipairs(GetModelCatalog("vehicles")) do
    print(entry.hash, entry.model, entry.label, entry.category)
end
```

See also: GetAllVehicleModels, CreateVehicle (layer), CreatePed
