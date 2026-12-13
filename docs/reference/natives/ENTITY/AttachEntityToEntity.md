---
name: AttachEntityToEntity
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# AttachEntityToEntity

Attaches a child entity to a parent at a bone-relative offset and orientation.

```lua
AttachEntityToEntity(child: Entity, parent: Entity, boneIndex: integer, offset: vector3, rotation: vector3, attachmentOption: boolean, softPin: boolean, collisionEnabled: boolean, attachmentMode: boolean, rotationOrder: integer): void
```

## Parameters

- `child` (Entity): Handle of the entity mounted on the parent.
- `parent` (Entity): Handle of the entity that carries the child.
- `boneIndex` (integer): Zero-based index in this skeleton. Obtain it for the same model and reject a negative lookup result. Observed values (0).
- `offset` (vector3): Displacement from the reference origin along its axes, in metres.
- `rotation` (vector3): Euler angles around the three axes, in radians.
- `attachmentOption` (boolean): Attachment switch. Behaviour when changed in isolation remains unconfirmed. Observed values (0).
- `softPin` (boolean): Attachment switch. Behaviour when changed in isolation remains unconfirmed. Observed values (0).
- `collisionEnabled` (boolean): True enables collision handling. False disables it. Observed values (0).
- `attachmentMode` (boolean): Attachment switch. Behaviour when changed in isolation remains unconfirmed. Observed values (0).
- `rotationOrder` (integer): Euler rotation order, 0 to 5. Use the order used to produce the angles. Order 2 occurs with entity rotations. Observed values (2).

## Returns

No return value.

## Notes

Experimental client call.

See also: SetEntityCollision, GetEntityBoneIndexByName, IsEntityAttached
