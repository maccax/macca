---
name: ResetMinimapFow
kind: native
category: MAP
status: stable
confidence: strong
---

# ResetMinimapFow

Resets the exploration mask for the specified minimap layer.

```lua
ResetMinimapFow(layerHash: Hash): void
```

## Parameters

- `layerHash` (Hash): Name key selecting a minimap exploration layer. Observed examples include 0x36548962.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetMinimapFow(layerHash)
```
