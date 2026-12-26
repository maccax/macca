---
name: PlayPain
kind: native
category: AUDIO
status: stable
confidence: strong
---

# PlayPain

Plays a pain sound for a ped. The reason selector accepts codes 0 through 13.

```lua
PlayPain(ped: Ped, reason: integer, intensity: number, painOption: boolean = false): void
```

## Parameters

- `ped` (Ped): Ped whose speech, audio or path state is used. Supply a live ped handle.
- `reason` (integer): Pain reason selector, 0 through 13 inclusive. The names of the fourteen reasons are not known yet.
- `intensity` (number): Floating-point strength of the specified effect. Clamping and absolute units are not confirmed yet.
- `painOption` (boolean): Additional pain playback switch. Its effect is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
PlayPain(PlayerPedId(), 0, 1.0, true)
```
