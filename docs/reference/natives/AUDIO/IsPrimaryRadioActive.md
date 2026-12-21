---
name: IsPrimaryRadioActive
kind: native
category: AUDIO
status: stable
confidence: strong
---

# IsPrimaryRadioActive

Checks whether the primary radio controller is active. Another radio can still be selected if this returns false.

```lua
IsPrimaryRadioActive(): boolean
```

## Returns

Checks whether the primary radio controller is active. Another radio can still be selected if this returns false.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPrimaryRadioActive())
```
