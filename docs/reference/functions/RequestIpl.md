---
name: RequestIpl
kind: function
category: STREAMING
status: stable
confidence: verified
---

# RequestIpl

Puts a layer of the world in place by its name: barriers, scenery, with their collision.

```lua
RequestIpl(name: string): void
```

## Parameters

- `name` (string): Name of the layer in the game files, such as 'lo_rtrk_track_basic_loop'; upper and lower case are the same.

## Returns

No return value.

## Notes

Client only. As in the previous game. The game only knows the number of a layer, which Macca works out from its name: a misspelled name does nothing. It is the name of the layer, not of the map file: survivor_city, not sea_cargo_02_survivor_city. The text of a number ('0x...') also works. A switch, not a counter: asked for twice and removed once, a layer is gone, even for the other resource that wanted it (seen in game on 24/12/2026 with eight layers). 367 of the 1,519 are there when the game starts: [map-layers.md](../map-layers.md) has them all. IsIplActive changes at once; the scenery follows within two or three seconds.

## Example

```lua
-- The barriers of the basic loop in Gellhorn.
RequestIpl('lo_rtrk_track_basic_loop')
while not IsIplActive('lo_rtrk_track_basic_loop') do Wait(100) end
-- later:
RemoveIpl('lo_rtrk_track_basic_loop')
```

See also: RemoveIpl, IsIplActive, RequestIplHash, RequestWorldState
