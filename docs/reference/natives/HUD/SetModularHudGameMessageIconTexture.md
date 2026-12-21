---
name: SetModularHudGameMessageIconTexture
kind: native
category: HUD
status: stable
confidence: strong
---

# SetModularHudGameMessageIconTexture

Sets the texture of the game message icon in the modular HUD.

```lua
SetModularHudGameMessageIconTexture(textureId: int64): void
```

## Parameters

- `textureId` (int64): Full tiled texture ID.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetModularHudGameMessageIconTexture(0)
```
