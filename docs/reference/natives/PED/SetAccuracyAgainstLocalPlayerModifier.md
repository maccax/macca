---
name: SetAccuracyAgainstLocalPlayerModifier
kind: native
category: PED
status: stable
confidence: strong
---

# SetAccuracyAgainstLocalPlayerModifier

Sets the ped's accuracy modifier against the local player.

```lua
SetAccuracyAgainstLocalPlayerModifier(ped: Ped, multiplier: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `multiplier` (number): Accuracy scaling factor. A negative value takes a separate reset path. Observed values include 1, 10.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetAccuracyAgainstLocalPlayerModifier(PlayerPedId(), 1.0)
```

See also: GetAccuracyAgainstLocalPlayerModifier
