---
name: RestorePedInjuredOnGroundBehaviour
kind: native
category: PED
status: experimental
confidence: verified
---

# RestorePedInjuredOnGroundBehaviour

Allows the injured ground behaviour again.

```lua
RestorePedInjuredOnGroundBehaviour(ped: Ped): void
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- this character may lie injured on the ground again
local function asUsual(ped)
    RestorePedInjuredOnGroundBehaviour(ped)
end
```
