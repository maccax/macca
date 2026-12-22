---
name: NavmeshActivateSwap
kind: native
category: PATH
status: stable
confidence: verified
---

# NavmeshActivateSwap

Uses another walkable ground: the one of a place put there by a layer (RequestIpl), such as the city of a mini-game.

```lua
NavmeshActivateSwap(swapId: int64): integer
```

## Parameters

- `swapId` (int64): The walkable ground to use: its name, such as 'minigame_survivor', or its 64-bit number as text ('0x...').

## Returns

The constant integer 1, including before the queued change has been applied.

## Notes

Client only. Seen in game on 22/12/2026. Without it, a character of that city stands still (0.5 m in 7 s); with it, it crosses 18 m in 4 s. The name is not the name of the layer. It returns 1 and NavmeshIsSwapActive says true even for a number that means nothing: check with GetSafeCoordForPed that a character can stand there.

## Example

```lua
-- Freedom City: its scenery, then the ground its characters walk on
RequestIpl('survivor_city')
NavmeshActivateSwap('minigame_survivor')
```

See also: NavmeshDeactivateSwap, RequestIpl, GetSafeCoordForPed
