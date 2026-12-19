---
name: RemovePropFromMinimap
kind: native
category: MAP
status: stable
confidence: strong
---

# RemovePropFromMinimap

Removes a prop representation from the minimap.

```lua
RemovePropFromMinimap(propId: int64): void
```

## Parameters

- `propId` (int64): 64-bit identifier of a minimap prop.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemovePropFromMinimap(0)
```
