---
name: IsPedDeadOrDying
kind: native
category: PED
status: experimental
confidence: verified
---

# IsPedDeadOrDying

Checks death or the dying state. An unresolved ped counts as dead.

```lua
IsPedDeadOrDying(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is dead, dying or no longer resolves to a ped.

## Notes

This version reads the ped alone.

See also: WasPedKnockedOut, IsPedFatallyInjured
