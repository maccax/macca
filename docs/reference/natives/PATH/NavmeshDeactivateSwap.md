---
name: NavmeshDeactivateSwap
kind: native
category: PATH
status: experimental
confidence: probable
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

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```

See also: NavmeshActivateSwap, NavmeshIsSwapActive
