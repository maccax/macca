---
name: DoesPlayerMatchMetroTrain
kind: native
category: PLAYER
status: stable
confidence: verified
---

# DoesPlayerMatchMetroTrain

Compares the current train with the local player's metro reference. Returns the fallback if comparison is unavailable.

```lua
DoesPlayerMatchMetroTrain(metroFallback: boolean): boolean
```

## Parameters

- `metroFallback` (boolean): Return value when comparison is unavailable.

## Returns

Compares the current train with the local player's metro reference. Returns the fallback if comparison is unavailable.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesPlayerMatchMetroTrain(true))
```
