---
name: TryGetPedLeftHandItem
kind: native
category: PED
status: stable
confidence: strong
---

# TryGetPedLeftHandItem

Tries to read the record for the item held in the ped's left hand.

```lua
TryGetPedLeftHandItem(ped: Ped): (boolean, bytes[40])
```

## Parameters

- `ped` (Ped): Live ped in the world.

## Returns

- `result` (boolean): Tries to read the record for the item held in the ped's left hand.
- `record` (bytes[40]): 40-byte record receiving the object reference and identifiers.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, record = TryGetPedLeftHandItem(PlayerPedId())
print(result, record)
```
