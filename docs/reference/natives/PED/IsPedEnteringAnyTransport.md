---
name: IsPedEnteringAnyTransport
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedEnteringAnyTransport(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
