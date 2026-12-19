---
name: NavmeshDeactivateSwap
kind: native
category: PATH
status: stable
confidence: verified
---

# NavmeshDeactivateSwap

Queues deactivation of a navigation mesh swap. The immediate return is always 1.

```lua
NavmeshDeactivateSwap(swapId: int64): integer
```

## Parameters

- `swapId` (int64): 64-bit identifier stored with the navigation swap request. Its construction is unconfirmed.

## Returns

The constant integer 1, including before the queued change has been applied.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(NavmeshDeactivateSwap(0))
```

See also: NavmeshActivateSwap, NavmeshIsSwapActive
