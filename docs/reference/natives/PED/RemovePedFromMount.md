---
name: RemovePedFromMount
kind: native
category: PED
status: experimental
confidence: probable
---

# RemovePedFromMount

Requests removal of a ped from its mount.

```lua
RemovePedFromMount(ped: Ped, mountOptionA: boolean, mountOptionB: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `mountOptionA` (boolean): Additional mount a switch. The effect of each state is unresolved.
- `mountOptionB` (boolean): Additional mount b switch. The effect of each state is unresolved.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
