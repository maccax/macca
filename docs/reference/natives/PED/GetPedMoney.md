---
name: GetPedMoney
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedMoney

Returns the amount in the ped's money field, from 0 to 65535.

```lua
GetPedMoney(ped: Ped): uint32
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

The amount in the ped's money field, from 0 to 65535.

## Notes

Client only. The relationship between this ped field and the protagonist's wallet or bank balance is not confirmed yet. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
print(GetPedMoney(PlayerPedId()))
```

See also: SetPedMoney, InventoryGetInventoryItemCountWithItemId
