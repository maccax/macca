---
name: AddNavmeshBlockingVolume
kind: native
category: PATH
status: stable
confidence: strong
---

# AddNavmeshBlockingVolume

Registers a volume as an obstacle for navigation and reports acceptance.

```lua
AddNavmeshBlockingVolume(volume: integer, nodeFlags: integer): boolean
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.
- `nodeFlags` (integer): Bit mask selecting navigation options. The complete bit assignments are not confirmed yet. Seen in the game: 65552, 24583, 23.

## Returns

True when the engine accepts the operation, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Macca releases what you got from it when your resource stops.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
print(AddNavmeshBlockingVolume(zone, 0))
```
