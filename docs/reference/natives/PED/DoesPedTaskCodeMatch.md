---
name: DoesPedTaskCodeMatch
kind: native
category: PED
status: experimental
confidence: strong
---

# DoesPedTaskCodeMatch

Checks whether the value recorded by a ped task matches the supplied code.

```lua
DoesPedTaskCodeMatch(ped: Ped, code: integer): boolean
```

## Parameters

- `ped` (Ped): Handle of the target ped.
- `code` (integer): Expected code on the ped's task.

## Returns

Boolean. Checks whether the value recorded by a ped task matches the supplied code.

## Notes

Experimental client call.

See also: IsPedShooting
