---
name: GetPedItemInteractionCodeWithOptions
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPedItemInteractionCodeWithOptions

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Looks up an item interaction code with an extra option. Failure can return -1.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- firstValue: first selection value
-- secondValue: second selection value
-- option: interaction calculation mode
print(GetPedItemInteractionCodeWithOptions(PlayerPedId(), firstValue, secondValue, option))
```
