---
name: IsLookInverted
kind: native
category: PAD
status: stable
confidence: strong
---

# IsLookInverted

Reads the active look-inversion setting.

```lua
IsLookInverted(): boolean
```

## Parameters

- None.

## Returns

True when the active look setting uses inversion.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsLookInverted())
```

See also: IsControlReleased, SetControlShake, IsControlJustReleased
