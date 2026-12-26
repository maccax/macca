---
name: RestorePedInjuredOnGroundBehaviour
kind: native
category: PED
status: experimental
confidence: verified
---

# RestorePedInjuredOnGroundBehaviour

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
