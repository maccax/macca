---
name: ForceIdleCamOff
kind: native
category: CAM
status: stable
confidence: strong
---

# ForceIdleCamOff

Forces the idle camera off, including one already running. Lift it with ReleaseIdleCamForce(true).

```lua
ForceIdleCamOff(optionA: boolean, optionB: boolean): void
```

## Parameters

- `optionA` (boolean): false, with optionB false, forces the idle camera off.
- `optionB` (boolean): see optionA.

## Returns

No return value.

## Notes

Client only. The other combinations of its two arguments are not known yet.

## Example

```lua
ForceIdleCamOff(false, false)
```

See also: BlockIdleCam, ReleaseIdleCamForce
