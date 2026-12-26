---
name: SetMinimapFowRevealVolume
kind: native
category: MAP
status: experimental
confidence: strong
---

# SetMinimapFowRevealVolume

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: identifier of an existing volume
-- layerHash: map discovery layer hash
SetMinimapFowRevealVolume(volumeId, layerHash)
```
