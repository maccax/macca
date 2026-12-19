---
name: IsIplActive
kind: function
category: STREAMING
status: stable
confidence: verified
---

# IsIplActive

Tells whether a layer of the world is in place, by its name.

```lua
IsIplActive(name: string): boolean
```

## Parameters

- `name` (string): Name of the layer in the game files, such as 'lo_rtrk_track_basic_loop'; upper and lower case are the same.

## Returns

true when the layer is in place, otherwise false.

## Notes

Client only. As in the previous game. The game only knows the number of a layer, which Macca works out from its name: a misspelled name does nothing. The text of a number ('0x...') also works.

## Example

```lua
-- The barriers of the basic loop in Gellhorn.
RequestIpl('lo_rtrk_track_basic_loop')
while not IsIplActive('lo_rtrk_track_basic_loop') do Wait(100) end
-- later:
RemoveIpl('lo_rtrk_track_basic_loop')
```

See also: RequestIpl, RemoveIpl, IsIplActiveHash
