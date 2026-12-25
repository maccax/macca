---
name: TryGetPedRightHandItem
kind: native
category: PED
status: experimental
confidence: strong
---

# TryGetPedRightHandItem

Tries to read the record for the item held in the ped's right hand.

```lua
TryGetPedRightHandItem(ped: Ped): (boolean, bytes[40])
```

## Parameters

- `ped` (Ped): Live ped in the world.

## Returns

- `result` (boolean): Tries to read the record for the item held in the ped's right hand.
- `record` (bytes[40]): 40-byte record receiving the object reference and identifiers.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(TryGetPedRightHandItem(PlayerPedId()))
```
