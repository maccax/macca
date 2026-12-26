---
name: SetPedMoney
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedMoney

Sets the ped's carried money field.

```lua
SetPedMoney(ped: Ped, amount: integer): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `amount` (integer): Carried money, 0-65535. A negative value is ignored. Larger values retain only the low 16 bits.

## Returns

No return value.

## Notes

Client only. The relationship between this ped field and the protagonist's wallet or bank balance is not confirmed yet. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
local function setCarriedMoney(ped, amount)
    if amount >= 0 and amount <= 65535 then SetPedMoney(ped, amount) end
end
```

See also: InventoryGetInventoryItemCountWithItemId, GetPedMoney
