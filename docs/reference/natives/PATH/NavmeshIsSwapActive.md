---
name: NavmeshIsSwapActive
kind: native
category: PATH
status: experimental
confidence: probable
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

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```

See also: NavmeshActivateSwap, NavmeshDeactivateSwap
