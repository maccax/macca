---
name: ReleaseIdleCamForce
kind: native
category: CAM
status: experimental
confidence: probable
---

# ReleaseIdleCamForce

Lifts the forced idle camera state set by ForceIdleCamOff, so the game decides again.

```lua
ReleaseIdleCamForce(release: boolean): void
```

## Parameters

- `release` (boolean): true lifts what ForceIdleCamOff imposed.

## Returns

No return value.

## Notes

Client only. Not seen in game yet.

## Example

```lua
ReleaseIdleCamForce(true)
```

See also: BlockIdleCam, ForceIdleCamOff
