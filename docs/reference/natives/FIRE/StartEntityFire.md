---
name: StartEntityFire
kind: native
category: FIRE
status: stable
confidence: probable
---

# StartEntityFire

Starts a fire attached to a world entity.

```lua
StartEntityFire(entity: Entity, fireScale: number, boneIndex: integer, fireFlags: uint32): void
```

## Parameters

- `entity` (Entity): Existing world entity whose fire state is being inspected or changed.
- `fireScale` (number): Single-precision fire setting. Its scale and fallback value are unknown.
- `boneIndex` (integer): Likely bone index. Only zero has been observed and the role is unconfirmed.
- `fireFlags` (uint32): Fire behaviour mask. Zero sets no optional bits. The individual gameplay effects are unconfirmed.

## Returns

No return value.

## Notes

Client only. The largest finite single-precision value occurs with both integer options zero. Its meaning as a sentinel is unconfirmed. Seen in game on 23/12/2026: the entity burns. A ped on fire dies in less than 0.6 s, whatever its health, even given back ten times a second. With SetEntityProofs(ped, 2, false) set just after, it burns for five seconds without losing health; set before, it does not catch fire (measured in game on 24/12/2026).

## Example

```lua
StartEntityFire(PlayerPedId(), 1.0, 0, 0)
```

See also: IsEntityOnFire, StopEntityFire, IsEntityBeingDamagedByFire
