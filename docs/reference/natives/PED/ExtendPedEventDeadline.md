---
name: ExtendPedEventDeadline
kind: native
category: PED
status: stable
confidence: strong
---

# ExtendPedEventDeadline

Extends a behavior deadline if the new time is later.

```lua
ExtendPedEventDeadline(ped: Ped, bank: integer, delay: integer): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `bank` (integer): Existing series number. Only the low byte is read.
- `delay` (integer): Positive delay added to the current counter. Unit not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- bank: a series the ped already has.
ExtendPedEventDeadline(PlayerPedId(), bank, 1000)
```
