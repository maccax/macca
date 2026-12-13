---
name: SetAccuracyAgainstLocalPlayerModifier
kind: native
category: PED
status: experimental
confidence: strong
---

# SetAccuracyAgainstLocalPlayerModifier

Sets the ped’s accuracy modifier against the local player.

```lua
SetAccuracyAgainstLocalPlayerModifier(ped: Ped, multiplier: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `multiplier` (number): Accuracy scaling factor. A negative value takes a separate reset path. Observed values include 1, 10.

## Returns

No return value.

## Notes

Client only.

See also: GetAccuracyAgainstLocalPlayerModifier
