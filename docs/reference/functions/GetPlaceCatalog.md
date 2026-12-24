---
name: GetPlaceCatalog
kind: function
category: MAP
status: stable
confidence: verified
---

# GetPlaceCatalog

Lists the named places of the map: shops, banks, garages, restaurants, homes, streets, stunt jumps, regions.

```lua
GetPlaceCatalog(category?: string, language?: string): PlaceEntry[]
```

## Parameters

- `category` (string): Only the places of this category: boats, cars, food, homes, jumps, leisure, nature, others, public, regions, shops, streets, travel or work. Without it: all.
- `language` (string): The language of the labels: "en" or "fr"; another one gives English. Without it: the language of the player on the client, English on the server.

## Returns

Array starting at 1. Each entry has name (its name in the game), label (the name to show), category, coords (vector3, the first place) and spots (every place where it is: a bank has several branches).

## Notes

Client and server. The coordinates come from the data of the game, on the ground most of the time: before moving a player there, wait for the ground (HasCollisionLoadedAroundPosition) and look for a safe place next to it (GetSafeCoordForPed). An unknown category raises a Lua error that lists them.

## Example

```lua
-- every branch of a bank
for _, place in ipairs(GetPlaceCatalog('public')) do
    if place.name == 'location_fleecabank' then
        for _, spot in ipairs(place.spots) do print(place.label, spot) end
    end
end
```

See also: GetSafeCoordForPed, HasCollisionLoadedAroundPosition, GetModelCatalog
