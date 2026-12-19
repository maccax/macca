---
name: RemoveAllStickyBombsFromEntity
kind: native
category: NETWORK
status: stable
confidence: verified
---

# RemoveAllStickyBombsFromEntity

The single-player implementation of this network command leaves attached sticky bombs in place.

```lua
RemoveAllStickyBombsFromEntity(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveAllStickyBombsFromEntity()
```
