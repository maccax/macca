---
name: GetCurrentPedItemInteractionCode
kind: native
category: PED
status: experimental
confidence: strong
---

# GetCurrentPedItemInteractionCode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the active ped item interaction code, or -1 if unavailable.

```lua
GetCurrentPedItemInteractionCode(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped to use.

## Returns

Reads the active ped item interaction code, or -1 if unavailable.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetCurrentPedItemInteractionCode(PlayerPedId()))
```
