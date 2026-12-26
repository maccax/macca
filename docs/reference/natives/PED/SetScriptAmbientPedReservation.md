---
name: SetScriptAmbientPedReservation
kind: native
category: PED
status: stable
confidence: strong
---

# SetScriptAmbientPedReservation

Submits a count and a switch for a keyed reservation during ambient-ped setup.

```lua
SetScriptAmbientPedReservation(key: integer, count: integer, enabled: boolean): void
```

## Parameters

- `key` (integer): Lookup key for the selected registry. Its accepted keys are not known yet.
- `count` (integer): Number of ambient ped slots requested.
- `enabled` (boolean): True requests the enabled state and false the disabled state.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetScriptAmbientPedReservation(0, 0, true)
```

See also: GetNumReservedAmbientPedsDesired
