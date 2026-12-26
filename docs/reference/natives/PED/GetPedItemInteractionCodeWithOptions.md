---
name: GetPedItemInteractionCodeWithOptions
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedItemInteractionCodeWithOptions

Looks up an item interaction code with an extra option. Failure can return -1.

```lua
GetPedItemInteractionCodeWithOptions(ped: Ped, firstValue: integer, secondValue: integer, option: integer): integer
```

## Parameters

- `ped` (Ped): Ped to use.
- `firstValue` (integer): First selection value.
- `secondValue` (integer): Second selection value.
- `option` (integer): Interaction calculation mode.

## Returns

The item interaction code for the selected option, possibly -1 on failure.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedItemInteractionCodeWithOptions(PlayerPedId(), 0, 0, 0))
```
