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
ForceIdleCamOff(optionA: boolean = false, optionB: boolean = false): void
```

## Parameters

- `optionA` (boolean): Blocks the idle camera in both cases; true leaves an exception, whose visible effect is still to be confirmed. Give false.
- `optionB` (boolean): true seems to forget that the player has just acted. Give false.

## Returns

No return value.

## Notes

Client only. The other combinations of its two arguments are not known yet.

## Example

```lua
ForceIdleCamOff(false, false)
```

See also: BlockIdleCam, ReleaseIdleCamForce
