---
name: ReleaseIdleCamForce
kind: native
category: CAM
status: stable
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

Client only. Called in a resource's menus on 18/12/2026 without error; its own effect was not checked apart. Lifts the state set by ForceIdleCamOff.

## Example

```lua
ReleaseIdleCamForce(true)
```

See also: BlockIdleCam, ForceIdleCamOff
