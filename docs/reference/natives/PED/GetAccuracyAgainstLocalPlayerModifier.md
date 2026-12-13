---
name: GetAccuracyAgainstLocalPlayerModifier
kind: native
category: PED
status: experimental
confidence: strong
---

# GetAccuracyAgainstLocalPlayerModifier

Reads the ped’s accuracy modifier against the local player.

```lua
GetAccuracyAgainstLocalPlayerModifier(ped: Ped): number
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Ped’s accuracy modifier against the local player.

## Notes

Client only.

See also: SetAccuracyAgainstLocalPlayerModifier
