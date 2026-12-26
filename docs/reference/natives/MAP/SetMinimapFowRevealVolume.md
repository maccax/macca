---
name: SetMinimapFowRevealVolume
kind: native
category: MAP
status: stable
confidence: strong
---

# SetMinimapFowRevealVolume

Reveals the volume's sectors on the selected minimap fog of war layer.

```lua
SetMinimapFowRevealVolume(volumeId: integer, layerHash: Hash): void
```

## Parameters

- `volumeId` (integer): Identifier of an existing volume.
- `layerHash` (Hash): Map discovery layer hash.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetMinimapFowRevealVolume(0, layerHash)
```
