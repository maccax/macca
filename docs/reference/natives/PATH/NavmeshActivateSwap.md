---
name: NavmeshActivateSwap
kind: native
category: PATH
status: experimental
confidence: probable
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

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```

See also: NavmeshDeactivateSwap, NavmeshIsSwapActive
