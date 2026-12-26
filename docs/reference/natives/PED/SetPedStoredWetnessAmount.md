---
name: SetPedStoredWetnessAmount
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedStoredWetnessAmount

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Changes the wetness level stored on the ped.

```lua
SetPedStoredWetnessAmount(ped: Ped, wetness: number): void
```

## Parameters

- `ped` (Ped): Ped in the world.
- `wetness` (number): Level to store, 0 and 1 observed.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetPedStoredWetnessAmount(PlayerPedId(), 1.0)
```
