---
name: NavmeshActivateSwap
kind: native
category: PATH
status: stable
confidence: verified
---

# NavmeshActivateSwap

Queues activation of a navigation mesh swap. The immediate return is always 1.

```lua
NavmeshActivateSwap(swapId: int64): integer
```

## Parameters

- `swapId` (int64): 64-bit identifier stored with the navigation swap request. Its construction is unconfirmed.

## Returns

The constant integer 1, including before the queued change has been applied.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(NavmeshActivateSwap(0))
```

See also: NavmeshDeactivateSwap, NavmeshIsSwapActive
