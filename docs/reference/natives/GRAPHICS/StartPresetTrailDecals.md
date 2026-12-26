---
name: StartPresetTrailDecals
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# StartPresetTrailDecals

Starts a decal trail with a fixed preset. Its material is not confirmed yet.

```lua
StartPresetTrailDecals(trailValue: number): void
```

## Parameters

- `trailValue` (number): Float passed to trail creation, unit unknown.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
StartPresetTrailDecals(1.0)
```
