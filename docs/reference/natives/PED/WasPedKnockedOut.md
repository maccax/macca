---
name: WasPedKnockedOut
kind: native
category: PED
status: stable
confidence: strong
---

# WasPedKnockedOut

Tells whether a ped is knocked out.

```lua
WasPedKnockedOut(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true while the ped is knocked out, otherwise false.

## Notes

Client only. Checked in game on 22/12/2026: true from TaskKnockedOut until the ped gets up. For another player it reads false: say it with a state bag.

## Example

```lua
print(WasPedKnockedOut(PlayerPedId()))
```

See also: TaskKnockedOut, IsPedDeadOrDying
