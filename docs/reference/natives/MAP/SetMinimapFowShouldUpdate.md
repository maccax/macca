---
name: SetMinimapFowShouldUpdate
kind: native
category: MAP
status: stable
confidence: strong
---

# SetMinimapFowShouldUpdate

Toggles updates to the minimap exploration mask for a map layer.

```lua
SetMinimapFowShouldUpdate(enabled: boolean, layerHash: Hash): void
```

## Parameters

- `enabled` (boolean): True enables the named behavior. False disables it. Observed examples include false, true.
- `layerHash` (Hash): Name key selecting a minimap exploration layer. Observed examples include 0x36548962, 0x00000000.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetMinimapFowShouldUpdate(true, layerHash)
```
