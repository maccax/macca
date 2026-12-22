---
name: NavmeshIsSwapActive
kind: native
category: PATH
status: stable
confidence: verified
---

# NavmeshIsSwapActive

Checks whether a navigation mesh swap is active.

```lua
NavmeshIsSwapActive(swapId: int64): boolean
```

## Parameters

- `swapId` (int64): The walkable ground to use: its name, such as 'minigame_survivor', or its 64-bit number as text ('0x...').

## Returns

True if a navigation mesh swap is active, otherwise false.

## Notes

Client only. Seen in game on 22/12/2026. True as soon as NavmeshActivateSwap was called, even with a number that means nothing: it does not prove that characters can walk there.

## Example

```lua
print(NavmeshIsSwapActive('minigame_survivor'))
```

See also: NavmeshActivateSwap, GetSafeCoordForPed
