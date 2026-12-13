---
name: IsPedEnteringAnyTransport
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedEnteringAnyTransport

Checks whether the ped is entering a form of transport.

```lua
IsPedEnteringAnyTransport(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is entering a form of transport, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
