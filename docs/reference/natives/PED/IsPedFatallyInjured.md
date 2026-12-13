---
name: IsPedFatallyInjured
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedFatallyInjured

Checks whether the ped is fatally injured.

```lua
IsPedFatallyInjured(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is fatally injured, otherwise false.

## Notes

Client only.

See also: WasPedKnockedOut, IsPedDeadOrDying
