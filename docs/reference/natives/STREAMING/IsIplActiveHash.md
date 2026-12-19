---
name: IsIplActiveHash
kind: native
category: STREAMING
status: stable
confidence: strong
---

# IsIplActiveHash

Tells whether a layer of the world is in place.

```lua
IsIplActiveHash(iplId: int64): boolean
```

## Parameters

- `iplId` (int64): The 64-bit identifier of the layer, as text: '0xE527E53C6FD1A159'.

## Returns

true when the layer is in place, otherwise false.

## Notes

Client only. Seen in game on 19/12/2026 in races. This takes the number of the layer, as text: a Luau number cannot hold it. With its name, use RequestIpl, RemoveIpl and IsIplActive. To change a whole place, prefer RequestWorldState.

## Example

```lua
-- The barriers of the basic loop in Gellhorn.
local layer = '0xE527E53C6FD1A159'
RequestIplHash(layer)
while not IsIplActiveHash(layer) do Wait(100) end
-- later:
RemoveIplHash(layer)
```

See also: RequestIplHash, RemoveIplHash, RequestWorldState
