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
GetModelCatalog(kind: string, language?: string): ModelEntry[]
```

## Parameters

- `kind` (string): Catalogue name: vehicles, peds or weapons. Singular forms also work, ignoring ASCII case.
- `language` (string): The language of the labels: "en" or "fr"; another one gives English. Without it: the language of the player on the client, English on the server.

## Returns

Array starting at 1. Each entry has hash (signed 32-bit), model (name), label (the name to show), category ("sedan", "assault_rifles", "passers_by") and family ("cars", "rifles", "people"). Model and label can be empty.

## Notes

Client and server. An unknown catalogue name raises a Lua error. Use hash when the model name is empty. Category and family are fixed words, the same in every language: sort with them, and show your own words.

## Example

```lua
for _, entry in ipairs(GetModelCatalog("vehicles")) do
    if entry.family == "cars" then print(entry.model, entry.label, entry.category) end
end
```

See also: GetAllVehicleModels, CreateVehicle (layer), CreatePed, GetPlayerLanguage
