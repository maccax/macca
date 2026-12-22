---
name: GetPedItemInteractionCode
kind: native
category: MAP
status: stable
confidence: strong
---

# GetPedItemInteractionCode

Returns the result code for a ped and item interaction check.

```lua
GetPedItemInteractionCode(ped: Ped, interaction: Hash, itemKey: Hash): uint32
```

## Parameters

- `ped` (Ped): Handle of an existing ped.
- `interaction` (Hash): Interaction key to check.
- `itemKey` (Hash): Item record key.

## Returns

Returns the result code for a ped and item interaction check.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedItemInteractionCode(PlayerPedId(), interaction, itemKey))
```
