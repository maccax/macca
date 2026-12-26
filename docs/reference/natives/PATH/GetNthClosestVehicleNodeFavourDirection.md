---
name: GetNthClosestVehicleNodeFavourDirection
kind: native
category: PATH
status: experimental
confidence: probable
---

# GetNthClosestVehicleNodeFavourDirection

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Finds a nearby road node in the direction of a second point and writes its position and a likely heading.

```lua
GetNthClosestVehicleNodeFavourDirection(position: vector3, preferredPoint: vector3, rank: integer = 0, nodeOut: address[16], headingOut: address[4], optionsRef: address[80], flags: uint32 = 1): boolean
```

## Parameters

- `position` (vector3): World-space location as x, y and z in metres.
- `preferredPoint` (vector3): Second world point. Its horizontal displacement from the start defines the preferred direction.
- `rank` (integer): Rank of the candidate node in the proximity search. Seen in the game: 0.
- `nodeOut` (address[16]): Writable 16-byte buffer aligned to 16 bytes for the selected position.
- `headingOut` (address[4]): Four-byte output for a single-precision number, likely a heading.
- `optionsRef` (address[80]): 80-byte structure aligned to 16 bytes, including spatial data and masks. The full layout is unknown.
- `flags` (uint32): Search options. The engine also sets the bits with values 256 and 512.

## Returns

True for a successful query. Consume the output fields only on success.

## Notes

Research signature only. This calling convention has no supported Lua binding.
