---
name: GetAccuracyAgainstLocalPlayerModifier
kind: native
category: PED
status: stable
confidence: strong
---

# GetAccuracyAgainstLocalPlayerModifier

Reads the ped's accuracy modifier against the local player.

```lua
GetAccuracyAgainstLocalPlayerModifier(ped: Ped): number
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Ped's accuracy modifier against the local player.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetAccuracyAgainstLocalPlayerModifier(PlayerPedId()))
```

See also: SetAccuracyAgainstLocalPlayerModifier
