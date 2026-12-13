---
name: WasPedKnockedOut
kind: native
category: PED
status: experimental
confidence: strong
---

# WasPedKnockedOut

Checks whether the ped was knocked unconscious.

```lua
WasPedKnockedOut(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped was knocked unconscious, otherwise false.

## Notes

Client only.

See also: IsPedDeadOrDying, IsPedFatallyInjured
