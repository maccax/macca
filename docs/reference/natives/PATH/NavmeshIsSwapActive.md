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

- `swapId` (int64): 64-bit identifier stored with the navigation swap request. Its construction is unconfirmed.

## Returns

True if a navigation mesh swap is active, otherwise false.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(NavmeshIsSwapActive(0))
```

See also: NavmeshActivateSwap, NavmeshDeactivateSwap
