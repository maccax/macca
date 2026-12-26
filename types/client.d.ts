// Made from the same cards as docs/reference: tell us about a mistake in an issue, this file is written again at each version.
/// <reference path="./runtime.d.ts" />

/** Sends an event to the server. */
declare function emitNet(name: string, ...args: any[]): void;
declare function TriggerServerEvent(name: string, ...args: any[]): void;
/** The same for a large message, sent piece by piece: at most `bytesPerSecond`. */
declare function TriggerLatentServerEvent(name: string, bytesPerSecond: number, ...args: any[]): void;
declare const LocalPlayer: { readonly state: State };
/** Sends a message to the page of this resource. */
declare function SendNUIMessage(message: any): void;
/** Answers `fetch('https://<resource>/<name>')` of the page: `cb` sends the answer, once. */
declare function RegisterNUICallback(name: string, f: (data: any, cb: (answer: any) => void) => void): EventHandler;
/** The pieces a ped wears: kit, state, name of the slot, name of the piece. */
type ClothesPiece = [kit: number, state: number, slot?: string, name?: string];
declare function GetPedClothes(ped: Ped): ClothesPiece[];
declare function GetPedBodyParts(ped: Ped): ClothesPiece[];
/** Each piece by its name ("tie_front_shrug_black_crochet") or its codes. */
declare function SetPedClothes(ped: Ped, pieces: string | (string | ClothesPiece)[]): void;

/**
 * Applies a faction pardon to the ped.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param factionHash Faction name or hash. Use "law" for the police.
 * @param enabled Pardon switch for the faction. Both states are used. Persistence is not confirmed yet.
 */
declare function AbsolvePedByFaction(ped: Ped, factionHash: Hash, enabled: boolean): void;
/**
 * Acquires a class-6 request slot from a locked pool and returns its token.
 * @returns Token for a class-6 request slot.
 */
declare function AcquireRequestToken(): number;
/**
 * Activates the named slow-motion audio mode.
 * @param modeHash Name key of a slow-motion audio mode.
 */
declare function ActivateAudioSlowmoMode(modeHash: Hash): void;
/**
 * Puts a set of furniture, walls or things in an interior: the same flat can be lived in, empty, being painted, or full of boxes. It is there on the same frame.
 * @param interior Number of the interior, from GetInteriorAtCoords.
 * @param setHash The set, by its name or its hash: interior-sets.md has the 5,111 of them.
 * @param variant Role unknown: leave 0.
 * @param updateOption Role unknown: leave true.
 */
declare function ActivateInteriorEntitySet(interior: number, setHash: Hash, variant?: number, updateOption?: boolean): void;
/**
 * Activates physics for the supplied entity.
 * @param entity Current handle of the world entity to inspect or change.
 */
declare function ActivatePhysics(entity: Entity): void;
/**
 * Adds an ambient avoidance restriction to a volume using two population masks and optional filters.
 * @param volumeId Existing volume identifier for the population restriction.
 * @param includeFlags Population inclusion mask. Only the low 29 bits are retained.
 * @param excludeFlags Population exclusion mask. Only the low 29 bits are retained.
 * @param restrictionKey Optional restriction lookup key. Zero omits the lookup. The key list is not confirmed yet.
 * @param firstFilter Filter value passed to a separate population restriction filter. The accepted values are not confirmed yet.
 * @param secondFilter Filter value passed to a separate population restriction filter. The accepted values are not confirmed yet.
 * @param restrictionMode Mode used to create the restriction entry. Zero occurs. Other modes are not confirmed yet.
 */
declare function AddAmbientAvoidanceRestriction(volumeId: number, includeFlags: number, excludeFlags: number, restrictionKey: number, firstFilter: number, secondFilter: number, restrictionMode: number): void;
/**
 * Adds a volume's bounds to a composite volume.
 * @param aggregate Handle of the destination composite volume.
 * @param volume Handle of a world volume, as returned by a volume creation call.
 */
declare function AddBoundsToAggregateVolume(aggregate: number, volume: number): void;
/**
 * Adds a circle to a list of five zones. A sixth circle replaces the oldest one. The effect inside each zone is unknown.
 * @param x Center X coordinate.
 * @param y Center Y coordinate.
 * @param radius Circle radius, also stored squared.
 */
declare function AddCircularZone(x: number, y: number, radius: number): void;
/**
 * Projects a texture on the ground or on a wall, in a colour of yours.
 * @param decalType The texture, by its name or its 32-bit hash.
 * @param position Centre of the decal, on the surface.
 * @param direction Where it is projected: vector3(0, 0, -1) for the ground.
 * @param side Its right side: it turns the picture.
 * @param width In metres, along side.
 * @param height In metres, across.
 * @param depth How far it reaches along direction
 * @param red 0 to 1, as an amount of light: a colour picked on a screen is converted first, (value / 255) ^ 2.2. #cc1a1a is 0.6, 0.01, 0.01.
 * @param green The same for green.
 * @param blue The same for blue.
 * @param opacity 0 to 1.
 * @param duration In seconds
 * @param isLongRange Seen from further away.
 * @param isDynamic Effect not known yet.
 * @param useComplexCollision Follows the detailed shape of the surface.
 * @param option Effect not known yet.
 * @returns The number of the decal, for RemoveDecal; 0 if nothing was placed.
 */
declare function AddDecal(decalType: Hash, position: Place, direction: Place, side: Place, width: number, height: number, depth: number, red: number, green: number, blue: number, opacity: number, duration: number, isLongRange?: boolean, isDynamic?: boolean, useComplexCollision?: boolean, option?: boolean): number;
/**
 * Creates a dispatch spawn exclusion from a volume. Failure can return -1.
 * @param volume Handle of a world volume, as returned by a volume creation call.
 * @returns Exclusion slot 0-15, or -1 when the volume does not exist or a full slot table.
 */
declare function AddDispatchSpawnBlockingArea(volume: number): number;
/**
 * Adds the tag to the entity and creates its component if needed.
 * @param entity World entity reference.
 * @param tagHash Key of the tag to add.
 */
declare function AddEntityTag(entity: Entity, tagHash: Hash): void;
/**
 * Adds an entity to an audio mixing group using the supplied fade.
 * @param entity Live world entity whose state is queried or changed.
 * @param mixGroupHash Name key for an audio mixing group.
 * @param fadeIn Fade duration for the mixing change. Zero requests an immediate transition. Time unit is not confirmed yet. Seen in the game: 0.
 */
declare function AddEntityToAudioMixGroup(entity: Entity, mixGroupHash: Hash, fadeIn: number): void;
/**
 * Adds an entity to a rendering mask at full intensity.
 * @param entity Current world entity handle.
 * @param maskMode Entity-mask channel or mode. The meanings of the individual codes are not confirmed yet. Seen in the game: 4.
 */
declare function AddEntityToEntityMask(entity: Entity, maskMode: number): void;
/**
 * Adds an entity to a rendering mask with a chosen intensity.
 * @param entity Current world entity handle.
 * @param maskMode Entity-mask channel or mode. The meanings of the individual codes are not confirmed yet. Seen in the game: 5.
 * @param intensity Brightness or contribution multiplier for the selected effect. An upper limit is not confirmed yet. Seen in the game: 1.
 */
declare function AddEntityToEntityMaskWithIntensity(entity: Entity, maskMode: number, intensity: number): void;
/**
 * Adds the entity to the tracking-trail system.
 * @param entity Current handle of the world entity to inspect or change.
 */
declare function AddEntityTrackingTrails(entity: Entity): void;
/**
 * Creates an explosion at a world position.
 * @param position The place in the world.
 * @param explosionType What explodes, from 0 to 67: explosions.md has the list, with their damage and their radius. Seen from 38 metres: 6 a tall burst, 7, 11, 15 and 17 large ones, 8, 12, 18 and 34 a ball of fire that rises, 22 a red and green firework
 * @param damageScale How much it hurts, 1.0 for the normal damage.
 * @param audible true to hear it.
 * @param invisible false to see it.
 * @param shakeScale How much it shakes the camera.
 */
declare function AddExplosion(position: Place, explosionType: number, damageScale: number, audible: boolean, invisible: boolean, shakeScale?: number): void;
/**
 * Creates an explosion with a caller-selected visual effect.
 * @param position World coordinates in metres, in x, y, z order.
 * @param explosionType Explosion type identifier. Use a type defined for this game version. The full creation list is not confirmed yet.
 * @param effectId Visual effect identifier for the explosion. Its naming scheme and allowed identifiers are not confirmed yet.
 * @param damageScale Explosion scale, interpreted as a damage multiplier. The effective range and zero behaviour are not confirmed yet.
 * @param audible Probable sound switch. true is the observed setting for an attributed explosion.
 * @param invisible Probable visual suppression switch. false is the observed setting for an attributed explosion.
 * @param shakeScale Probable camera shake scale. 1.0 is observed for ordinary and attributed explosions. Its limits are not confirmed yet.
 */
declare function AddExplosionWithUserVfx(position: Place, explosionType: number, effectId: number, damageScale: number, audible: boolean, invisible: boolean, shakeScale: number): void;
/**
 * Adds a position to avoid to the current flee task. A positive value sets its duration in seconds.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param position World position in x, y, z order.
 * @param durationSeconds Duration in seconds.
 */
declare function AddFleeTargetCoords(ped: Ped, position: Place, durationSeconds: number): void;
/**
 * Adds a ped to avoid to the current flee task. A positive value sets the duration in seconds.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetPed Other character serving as the target.
 * @param durationSeconds Duration in seconds.
 */
declare function AddFleeTargetPed(ped: Ped, targetPed: Ped, durationSeconds: number): void;
/**
 * Adds a model to the event monitor or updates its two flags.
 * @param modelId Model name, or its hash (GetHashKey).
 * @param firstFlag First monitor flag. What it does is not known yet.
 * @param secondFlag Second monitor flag. What it does is not known yet.
 */
declare function AddModelToEventMonitor(modelId: Hash, firstFlag: boolean, secondFlag: boolean): void;
/**
 * Registers an oriented obstruction in the navigation mesh and returns its handle.
 * @param center World-space location as x, y and z in metres.
 * @param dimensions Size on the three local axes of the navigation obstruction.
 * @param heading Orientation angle. The angular unit and positive direction are not confirmed yet.
 * @param nodeFlags Bit mask selecting navigation options. The complete bit assignments are not confirmed yet.
 * @returns A navigation obstacle handle to use for later updates or removal.
 */
declare function AddNavmeshBlockingObject(center: Place, dimensions: Place, heading: number, nodeFlags: number): number;
/**
 * Registers a volume as an obstacle for navigation and reports acceptance.
 * @param volume Handle of a world volume, as returned by a volume creation call.
 * @param nodeFlags Bit mask selecting navigation options. The complete bit assignments are not confirmed yet. Seen in the game: 65552, 24583, 23.
 * @returns True when the engine accepts the operation, otherwise false.
 */
declare function AddNavmeshBlockingVolume(volume: number, nodeFlags: number): boolean;
/**
 * Requests navigation data around the point. Nearby requests with the same radius may be merged.
 * @param x Center X coordinate.
 * @param y Center Y coordinate.
 * @param radius Positive radius capped at 512.
 */
declare function AddNavmeshRequiredRegion(x: number, y: number, radius: number): void;
/**
 * Creates an explosion at a world position and attributes it to an entity.
 * @param owner Existing world entity to credit with the explosion. A null owner suppresses this request.
 * @param position World coordinates in metres, in x, y, z order.
 * @param explosionType Explosion type identifier. Use a type defined for this game version. The full creation list is not confirmed yet.
 * @param damageScale Explosion scale, interpreted as a damage multiplier. The effective range and zero behaviour are not confirmed yet.
 * @param audible Probable sound switch. true is the observed setting for an attributed explosion.
 * @param invisible Probable visual suppression switch. false is the observed setting for an attributed explosion.
 * @param shakeScale Probable camera shake scale. 1.0 is observed for ordinary and attributed explosions. Its limits are not confirmed yet.
 */
declare function AddOwnedExplosion(owner: Entity, position: Place, explosionType: number, damageScale: number, audible?: boolean, invisible?: boolean, shakeScale?: number): void;
/**
 * Registers up to eight distinct volumes for a ped to avoid. Duplicates and a ninth volume are ignored. The return value is always zero.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param volumeId Handle of an existing spatial volume.
 * @returns Zero on this version, including after registering a volume.
 */
declare function AddPedStayOutVolume(ped: Ped, volumeId: number): number;
/**
 * Gives a role of the conversation to a ped.
 * @param conversation The conversation, by its number in the game data.
 * @param ped The ped who speaks.
 * @param role Whose lines it says: a role of the conversation.
 */
declare function AddPedToConversation(conversation: Hash, ped: Ped, role: Hash): void;
/**
 * Adds a point to the current petrol decal trail.
 * @param position World position in metres, in x, y, z order.
 * @param trailValue Point opacity multiplier applied to the trail alpha channel.
 */
declare function AddPetrolTrailDecalInfo(position: Place, trailValue: number): void;
/**
 * Adds a point to the current petrol trail and scales the mark's opacity.
 * @param position World position.
 * @param trailValue Multiplier applied to the opacity component.
 */
declare function AddPetrolTrailPoint(position: Place, trailValue: number): void;
/**
 * Registers a newly allocated action entry for the selected owner and nonzero key.
 * @param ownerId Identifier of the action group to update.
 * @param key Lookup key for the selected registry. Its accepted keys are not known yet.
 */
declare function AddPlayerActionGroupEntry(ownerId: number, key: Hash): void;
/**
 * Adds the next point of the line.
 * @param x X of the place, or a vector3 for the three.
 * @param y Y of the place.
 * @param z Z of the place.
 * @returns Nothing.
 */
declare function AddPointToGpsCustomRoute(x: number, y: number, z: number): void;
/**
 * Adds the next place the route goes through.
 * @param x X of the place, or a vector3 for the three.
 * @param y Y of the place.
 * @param z Z of the place.
 * @returns Nothing.
 */
declare function AddPointToGpsMultiRoute(x: number, y: number, z: number): void;
/**
 * Puts a load of the game in a vehicle: crates in the bed of a pickup, tools in a boot, a surfboard, a coffee on the dashboard. The things keep their place while it drives, and go with it.
 * @param vehicle The vehicle to load.
 * @param propSetKey The load, by its hash: the game made each one for some models.
 */
declare function AddPropSetForVehicle(vehicle: Vehicle, propSetKey: Hash): void;
/**
 * Adds a prop representation to a minimap layer at horizontal coordinates.
 * @param propId 64-bit identifier of a minimap prop.
 * @param worldX Horizontal world coordinate in distance units along the indicated axis.
 * @param worldY Horizontal world coordinate in distance units along the indicated axis.
 * @param rotationAngle Orientation angle. The angular unit and positive direction are not confirmed yet. Seen in the game: 0.
 * @param mapLayer Selector forwarded with the minimap prop. Its layer mapping is not confirmed yet.
 */
declare function AddPropToMinimap(propId: number | string, worldX: number, worldY: number, rotationAngle: number, mapLayer: number): void;
/**
 * Adds an offset to a radio station's accumulated time when its time adjustment is unlocked. The boolean reports whether the offset was applied.
 * @param stationKey ID of the radio station to adjust.
 * @param timeOffset Positive or negative offset added to the station time. The unit is not confirmed yet.
 * @returns Boolean result of the test.
 */
declare function AddRadioStationTimeOffset(stationKey: number, timeOffset: number): boolean;
/**
 * Creates a relationship group of your own. Peds of a group that hates another attack it by themselves.
 * @param groupHash The name of your group, e.g. "zombies", or its hash.
 * @returns result (boolean) - true when the group exists, created now or already there. ; groupOut (Hash) - The hash of the group, the same as GetHashKey(name).
 */
declare function AddRelationshipGroup(groupHash: Hash): [boolean, number];
/**
 * Creates a scenario blocking area from a volume and a flag mask.
 * @param volumeId Handle of an existing spatial volume.
 * @param flags Blocking-area mask. Only the low ten bits are retained (0-1023). Seen in the game: 68, 71.
 * @returns Blocking-area identifier, or -1 when the volume does not exist.
 */
declare function AddScenarioBlockingVolume(volumeId: number, flags: number): number;
/**
 * Adds a type to the current script's filter for the group. Repeated registration keeps one entry.
 * @param group Queue group, 0 through 8.
 * @param eventType 32-bit event type selected for this group.
 */
declare function AddScriptEventType(group: number, eventType: Hash): void;
/**
 * Creates a shocking event tied to an entity and returns its ID or zero on failure.
 * @param eventType Event type number.
 * @param entity Source entity.
 * @param duration Likely duration, unit unknown.
 * @param effectA Response setting. Its exact role is unknown.
 * @param effectB Response setting. Its exact role is unknown.
 * @param effectC Response setting. Its exact role is unknown.
 * @param effectD Response setting. Its exact role is unknown.
 * @param effectE Response setting. Its exact role is unknown.
 * @param effectF Response setting. Its exact role is unknown.
 * @param offset Vector added to the position.
 * @param effectG Response setting. Its exact role is unknown.
 * @param eventValue Setting passed to the event.
 * @param eventFlag Option whose effect is still unknown.
 * @param optionA Option whose effect is still unknown.
 * @param optionB Option whose effect is still unknown.
 * @returns Creates a shocking event tied to an entity and returns its ID or zero on failure.
 */
declare function AddShockingEventForEntity(eventType: number, entity: Entity, duration: number, effectA: number, effectB: number, effectC: number, effectD: number, effectE: number, effectF: number, offset: Place, effectG: number, eventValue: number, eventFlag: boolean, optionA?: number, optionB?: number): number;
/**
 * Adds a number to the text being made.
 * @param number A number.
 * @param decimals Digits after the point, 2 by default.
 */
declare function AddTextComponentFloat(number: number, decimals?: number): void;
/**
 * Adds a whole number to the text being made.
 * @param number A whole number.
 */
declare function AddTextComponentInteger(number: number): void;
/**
 * The old name of AddTextComponentSubstringPlayerName.
 * @param text The text. ~r~ ~g~ ~b~ ~y~ ~p~ ~o~ ~c~ colour it, ~s~ goes back, ~n~ starts a new line, ~h~ makes it bold, ~INPUT_CONTEXT~ shows the key.
 */
declare function AddTextComponentString(text: string): void;
/**
 * Adds any text to the one being made.
 * @param text The text. ~r~ ~g~ ~b~ ~y~ ~p~ ~o~ ~c~ colour it, ~s~ goes back, ~n~ starts a new line, ~h~ makes it bold, ~INPUT_CONTEXT~ shows the key.
 */
declare function AddTextComponentSubstringPlayerName(text: string): void;
/**
 * Adds a kept text to the one being made.
 * @param key A name given to AddTextEntry.
 */
declare function AddTextComponentSubstringTextLabel(key: string): void;
/**
 * Keeps a text under a name, for this resource.
 * @param key A name of your choice.
 * @param text The text
 */
declare function AddTextEntry(key: string, text: string): void;
/**
 * Advances the game clock by the supplied time interval.
 * @param hours Signed interval in the indicated time unit to add to the game clock. Seen in the game: 0.
 * @param minutes Signed interval in the indicated time unit to add to the game clock. Seen in the game: 15, 0.
 * @param seconds Signed interval in the indicated time unit to add to the game clock. Seen in the game: 0.
 */
declare function AddToClockTime(hours: number, minutes: number, seconds: number): void;
/**
 * Adds to the selected counter up to its defined limit. Missing counters are ignored.
 * @param recordId Script record ID.
 * @param counterKey Counter key in the record definition.
 * @param amount Amount to add. Use a nonnegative value.
 */
declare function AddToScriptRecordCounter(recordId: number, counterKey: Hash, amount: number): void;
/**
 * Registers a rule with the train population system.
 * @param ruleData 64-byte train rule descriptor. The spatial fields depend on the rule mode (0-13).
 * @returns The registered train population rule ID, or -1 on failure.
 */
declare function AddTrainPopulationRule(ruleData: Uint8Array | string): number;
/**
 * Adds a boolean property to the volume. Refuses to overwrite an existing property.
 * @param volumeId Existing volume ID.
 * @param entryKey Volume property hash.
 * @param enabled True to enable, false to disable.
 * @returns Adds a boolean property to the volume. Refuses to overwrite an existing property.
 */
declare function AddVolumeEntryBool(volumeId: number, entryKey: Hash, enabled: boolean): boolean;
/**
 * Adds a key to a volume if missing. The component holding the collection is created if needed.
 * @param volumeId Volume to update.
 * @param entryHash Nonzero key to register once.
 */
declare function AddVolumeEntryByCode(volumeId: number, entryHash: Hash): void;
/**
 * Adds a 32-bit volume property without overwriting an existing value. Signed interpretation is not confirmed yet.
 * @param volumeId Existing volume ID.
 * @param entryKey Volume property hash.
 * @param value Integer value to pass.
 * @returns Adds a 32-bit volume property without overwriting an existing value. Signed interpretation is not confirmed yet.
 */
declare function AddVolumeEntryInt(volumeId: number, entryKey: Hash, value: number): boolean;
/**
 * Adds a conditional world event delay multiplier. Active factors multiply together.
 * @param eventId Key of the event whose delays are being configured.
 * @param flagHash Flag that must be active for the factor to apply.
 * @param multiplier Finite positive factor applied to the delay.
 */
declare function AddWorldEventDelayMultiplier(eventId: number, flagHash: Hash, multiplier: number): void;
/**
 * Adds a missing code to the world event group. The boolean alone does not confirm insertion.
 * @param groupId World event group to update.
 * @param code Nonzero code to add once.
 * @returns Boolean.
 */
declare function AddWorldEventGroupCode(groupId: number, code: number): boolean;
/**
 * Advances the game clock to the specified time of day.
 * @param hour Target hour of day, 0-23.
 * @param minute Target minute of day, 0-59.
 * @param second Target second of day, 0-59.
 */
declare function AdvanceClockTimeTo(hour: number, minute: number, second: number): void;
/**
 * Controls whether motion blur on this camera can decay.
 * @param camera Live scripted camera handle obtained from camera creation.
 * @param enabled True enables the named behaviour and false disables it.
 */
declare function AllowMotionBlurDecay(camera: Cam, enabled: boolean): void;
/**
 * Resolves an animated post-processing tag to a stack hash.
 * @param tagHash 32-bit identifier of the animation tag used to select an effect stack.
 * @returns 32-bit stack identifier selected for the tag, or 0 if none is available.
 */
declare function AnimpostfxGetStackhash(tagHash: Hash): number;
/**
 * Checks whether a post-processing stack is being preloaded.
 * @param stackHash 32-bit identifier of the post-processing stack.
 * @returns True if a post-processing stack is being preloaded.
 */
declare function AnimpostfxIsPreloadingByStackhash(stackHash: Hash): boolean;
/**
 * Checks whether the specified post-processing stack is playing.
 * @param stackHash 32-bit identifier of the post-processing stack. Examples include 0x5823444F, 0x6D417861, 0x9BFD2F56, 0x96145F10.
 * @returns True if the specified post-processing stack is playing.
 */
declare function AnimpostfxIsStackhashPlaying(stackHash: Hash): boolean;
/**
 * Plays an effect of the game over the whole picture, with its own movement: a pulse, a flash, a blur.
 * @param tagHash The effect, by its name or its hash. Seen in game: 'Player_HealthLowCritical', 'Player_HealthAdrenalinShot', 'Player_MeleeDodge', 'Player_BulletTime', 'Vehicle_NitrousBoost', 'Transition_KillCam' and 'Mission_BilFinale_SpecialFocus'. The other names of the group "Screen effects" of screen-filters.md are worth a try.
 */
declare function AnimpostfxPlayTag(tagHash: Hash): void;
/**
 * Plays the visual effect associated with a tag using a supplied mode.
 * @param tagHash Key of the effect tag to play.
 * @param mode Playback selector, zero for the simple command path.
 */
declare function AnimpostfxPlayTagWithMode(tagHash: Hash, mode: number): void;
/**
 * Requests preloading of the specified post-processing stack.
 * @param stackHash 32-bit identifier of the post-processing stack. Examples include 0x96145F10, 0xF810C956, 0xACF4945B, 0xA31CD3C3.
 */
declare function AnimpostfxPreloadPostfxByStackhash(stackHash: Hash): void;
/**
 * Sets one potency channel on an animated post-processing stack.
 * @param stackHash 32-bit identifier of the post-processing stack.
 * @param channel Index of the potency channel within the specified stack. Seen in the game: 0, 1, 2.
 * @param potency New channel value. Its range depends on the effect and is not confirmed yet.
 */
declare function AnimpostfxSetPotency(stackHash: Hash, channel: number, potency: number): void;
/**
 * Changes the strength of an animated post-processing stack.
 * @param stackHash 32-bit identifier of the post-processing stack. Examples include 0xAFF9D39C, 0x96145F10, 0xD8B88C67, 0xBC36141C.
 * @param strength Blend weight. Zero removes the contribution and 1 denotes full strength. The accepted interval is not confirmed yet. Seen in the game: 0, 0.25, 1.
 */
declare function AnimpostfxSetStrength(stackHash: Hash, strength: number): void;
/**
 * Places an animated screen effect in the world, for the effects that spread from a point.
 * @param stackHash The effect, as AnimpostfxGetStackhash gives it from a tag.
 * @param position Its place in the world.
 * @param scale 1.0 is what the game uses
 * @param optionA Effect not known yet.
 * @param optionB Effect not known yet.
 * @param optionC Effect not known yet.
 * @param optionD Effect not known yet.
 */
declare function AnimpostfxSetWorldPosition(stackHash: Hash, position: Place, scale?: number, optionA?: boolean, optionB?: boolean, optionC?: boolean, optionD?: boolean): void;
/**
 * Stops every screen effect that plays, those of the game too.
 */
declare function AnimpostfxStopAll(): void;
/**
 * Stops the post-processing stack identified by its hash.
 * @param stackHash 32-bit identifier of the post-processing stack. Examples include 0x5823444F, 0x96145F10, 0xD8B88C67, 0xBC36141C.
 */
declare function AnimpostfxStopStackhashPostfx(stackHash: Hash): void;
/**
 * Stops an effect started by AnimpostfxPlayTag.
 * @param tagHash The effect, by its name or its hash, as given to AnimpostfxPlayTag.
 */
declare function AnimpostfxStopTag(tagHash: Hash): void;
/**
 * Applies a saved configuration to the vehicle. True means the request was accepted.
 * @param vehicle Vehicle to inspect or change.
 * @param snapshotId ID of a saved configuration.
 * @param flags Flags passed as supplied. Combinations are not confirmed yet.
 * @returns Applies a saved configuration to the vehicle. True means the request was accepted.
 */
declare function ApplyCapturedVehicleConfiguration(vehicle: Vehicle, snapshotId: number, flags: number): boolean;
/**
 * Applies the base rank from the current context to the selected ped attribute.
 * @param ped Handle of the target ped.
 * @param attributeIndex Attribute whose base rank is set. The complete index list is not known yet.
 */
declare function ApplyContextAttributeBaseRank(ped: Ped, attributeIndex: number): void;
/**
 * Applies damage to a ped with a source and damage classification.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param damagePoints Damage amount in whole health points.
 * @param boneId Bone identifier, or -1 for the branch that does not select a specific bone. Seen in the game: 64744, -1.
 * @param entity Entity attributed as the source of damage.
 * @param damageOption Additional damage switch. What each state does is not known yet. Seen in the game: true.
 * @param damageId Optional damage classification. A negative value bypasses assignment. Seen in the game: 1285486694.
 */
declare function ApplyDamageToPed(ped: Ped, damagePoints: number, boneId: number, entity: Entity, damageOption: boolean | null, damageId: number): void;
/**
 * Applies a force at an offset from the entity's origin.
 * @param entity Current handle of the world entity to inspect or change.
 * @param forceType Force application mode. Units and the mode table depend on the simulation. Seen in the game: 3.
 * @param force Force or impulse components along x, y and z, interpreted according to forceType.
 * @param offset Displacement from the reference origin along its axes, in metres.
 * @param component Index of the receiving physics component on the entity. Seen in the game: 0.
 * @param localForce True uses the entity's axes for the force vector. Seen in the game: 0.
 * @param offsetOption Offset handling switch. The precise frame is not confirmed yet. Seen in the game: 1.
 * @param scaleByMass Requests scaling of the force by the entity's mass. Seen in the game: 1.
 * @param audioOption Additional force effect switch. Its audio effect is not confirmed yet. Seen in the game: 0.
 * @param scaleByTime Requests time-dependent scaling. The scaling factor is not confirmed yet. Seen in the game: 0, 1.
 */
declare function ApplyForceToEntity(entity: Entity, forceType: number, force: Place, offset: Place, component: number | null, localForce: boolean | null, offsetOption: boolean | null, scaleByMass: boolean | null, audioOption: boolean | null, scaleByTime: boolean): void;
/**
 * Applies a force at the entity's center of mass.
 * @param entity An entity that exists: otherwise nothing happens.
 * @param forceType 0 a force at the center of mass
 * @param force Vector to apply. Its scale depends on the mode.
 * @param localForce False uses world axes. True uses the entity's axes.
 * @param scaleByMass true takes the mass into account (for 4 and 5, axis by axis).
 * @param applyToChildren true applies the same force to the entities attached to it.
 */
declare function ApplyForceToEntityCenterOfMass(entity: Entity, forceType: number, force: Place, localForce: boolean, scaleByMass: boolean, applyToChildren: boolean): void;
/**
 * Applies a prepared outfit or clothing part to the ped.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param outfitRef Binary reference obtained from a completed outfit request, up to 16 bytes. Keep its bytes intact.
 * @param isPart true for a clothing part, false for a complete outfit.
 * @returns true if the prepared outfit or clothing part was applied, otherwise false.
 */
declare function ApplyInventoryItemToPed(ped: Ped, outfitRef: Uint8Array | string, isPart: boolean): boolean;
/**
 * Puts one of the four sets of damage marks of the game on the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param damagePackHash One of the four sets of marks of the game, by its number: 0x40149AAE, 0x4FD8E7BF, 0xE792CBAE or 0xD7D636E5. None has a known name.
 * @param damage Damage amount associated with this operation. The scale is not confirmed yet. Seen in the game: 0.
 * @param multiplier Scaling factor for the quantity named by this function. 1 represents unit scale. Seen in the game: 1, 0.7.
 */
declare function ApplyPedDamagePack(ped: Ped, damagePackHash: Hash, damage: number, multiplier: number): void;
/**
 * Applies the profile's wetness value to the ped's recognized zones.
 * @param ped Current ped handle.
 */
declare function ApplyPedWetnessToAllZones(ped: Ped): void;
/**
 * Applies a magnitude to a component selected by key on a vehicle. An optional entity identifies the source. The exact damage channel and units are not known yet.
 * @param vehicle Current vehicle handle.
 * @param componentKey Key looked up in the vehicle component table.
 * @param amount Single-precision value. Units and limits are not known yet.
 * @param firstOption Switch accepting false or true. What it does on its own is not known yet.
 * @param secondOption Switch accepting false or true. What it does on its own is not known yet.
 * @param sourceEntity Source of the operation. A null entity is accepted.
 * @param detail 32-bit integer. Which values are valid is not known yet.
 */
declare function ApplyVehicleComponentDamage(vehicle: Vehicle, componentKey: Hash, amount: number, firstOption: boolean, secondOption: boolean, sourceEntity: Entity, detail: number): void;
/**
 * Applies a damage amount computed by a rule to one part.
 * @param vehicle Vehicle to inspect or change.
 * @param componentKey Key of a component fitted to this model.
 * @param damageRule Hash of the rule that provides the amount.
 * @param additive True adds the amount. False targets this total.
 * @param sourceEntity Entity to credit for the damage.
 * @param detail Detail passed with the source. Values are not confirmed yet.
 */
declare function ApplyVehicleComponentDamageByRule(vehicle: Vehicle, componentKey: Hash, damageRule: Hash, additive: boolean, sourceEntity: Entity, detail: number): void;
/**
 * Evaluates a damage rule for each part in the group.
 * @param vehicle Vehicle to inspect or change.
 * @param partGroupHash Hash of the part group.
 * @param damageRule Hash of the rule that provides the amount.
 * @param additive True adds the amount. False targets this total.
 * @param sourceEntity Entity to credit for the damage.
 * @param detail Detail passed with the source. Values are not confirmed yet.
 */
declare function ApplyVehiclePartGroupDamageByRule(vehicle: Vehicle, partGroupHash: Hash, damageRule: Hash, additive: boolean, sourceEntity: Entity, detail: number): void;
/**
 * Applies a fixed preset to an existing vehicle. A preset can change paint, livery and parts.
 * @param vehicle Handle of the target vehicle.
 * @param presetHash Key of a fixed preset compatible with the model.
 */
declare function ApplyVehiclePreset(vehicle: Vehicle, presetHash: Hash): void;
/**
 * Applies components to a volume. Components of the same type may be replaced. The precise success condition is not confirmed yet.
 * @param volumeId Existing volume ID.
 * @param componentKey Key of the component definition to apply.
 * @returns Boolean result of the operation.
 */
declare function ApplyVolumeComponents(volumeId: number, componentKey: Hash): boolean;
/**
 * Checks whether the current ambient-ped reservations are ready.
 * @returns true if the current ambient-ped reservations are ready, otherwise false.
 */
declare function AreAllAmbientPedReservationsReady(): boolean;
/**
 * Checks whether all requested navigation mesh regions are loaded.
 * @returns True if all requested navigation mesh regions are loaded, otherwise false.
 */
declare function AreAllNavmeshRegionsLoaded(): boolean;
/**
 * Checks whether the vehicle has any available seats.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param seatOption Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @returns true if the vehicle has any available seats, otherwise false.
 */
declare function AreAnyVehicleSeatsFree(vehicle: Vehicle, seatOption?: boolean): boolean;
/**
 * Checks whether all requested vehicle prop sets are ready. May return true if there is nothing to wait for.
 * @param vehicle Available vehicle or null handle.
 * @returns Checks whether all requested vehicle prop sets are ready. May return true if there is nothing to wait for.
 */
declare function AreVehiclePropSetsReady(vehicle: Vehicle): boolean;
/**
 * Checks whether witnesses are active for the selected ped's law situation.
 * @param playerPed Current player character, normally PlayerPedId().
 * @returns True if the applicable witness check is active.
 */
declare function AreWitnessesActive(playerPed: Ped): boolean;
/**
 * Returns the armour capacity of the selected body zone, in armour points.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param zoneIndex Body armour zone index, 0 through 5.
 * @returns The armour capacity of the selected body zone, in armour points.
 */
declare function ArmourZoneMax(ped: Ped, zoneIndex: number): number;
/**
 * Changes the properties of an assisted movement route.
 * @param recordingId 32-bit identifier for a waypoint recording. Use the same identifier for loading and playback.
 * @param routeFlags Option bits for this operation. The effect of each bit is not confirmed yet.
 */
declare function AssistedMovementSetRouteProperties(recordingId: number, routeFlags: number): void;
/**
 * Attaches a nonzero key to a player action in a fixed mode.
 * @param actionId Existing action identifier.
 * @param actionKey 32-bit key. The complete list is not known yet.
 */
declare function AttachAlternatePlayerActionCode(actionId: number, actionKey: Hash): void;
/**
 * Attaches a scripted camera to an entity with a spatial offset.
 * @param camera Live scripted camera handle obtained from camera creation.
 * @param entity Current world entity handle.
 * @param offset Displacement along x, y and z in metres, measured from the attachment or target position.
 * @param relative Selects the reference frame for the offset. The exact effect of the two states on each attachment type requires confirmation.
 */
declare function AttachCamToEntity(camera: Cam, entity: Entity, offset: Place, relative: boolean): void;
/**
 * Attaches a scripted camera to a ped bone at a spatial offset.
 * @param camera Live scripted camera handle obtained from camera creation.
 * @param ped Live ped handle.
 * @param boneId Ped bone identifier. The value 21030 is used for a camera attachment.
 * @param offset Displacement along x, y and z in metres, measured from the attachment or target position.
 * @param relative Selects the reference frame for the offset. The exact effect of the two states on each attachment type requires confirmation.
 */
declare function AttachCamToPedBone(camera: Cam, ped: Ped, boneId: number, offset: Place, relative: boolean): void;
/**
 * Attaches a combat behaviour point to an entity while preserving its initial position.
 * @param behaviourKey Combat behaviour key.
 * @param entity Valid world entity.
 */
declare function AttachCombatBehaviourToEntity(behaviourKey: Hash, entity: Entity): void;
/**
 * Attaches a combat behaviour to a local point on an entity.
 * @param behaviourKey Combat behaviour key.
 * @param entity Valid world entity.
 * @param offset Offset in the entity's local axes.
 */
declare function AttachCombatBehaviourToEntityWithOffset(behaviourKey: Hash, entity: Entity, offset: Place): void;
/**
 * Attaches a child entity to a parent at a bone-relative offset and orientation.
 * @param child Handle of the entity mounted on the parent.
 * @param parent Handle of the entity that carries the child.
 * @param boneIndex Zero-based index in this skeleton. Obtain it for the same model and reject a negative lookup result. Seen in the game: 0.
 * @param offset Displacement from the reference origin along its axes, in metres.
 * @param rotation Euler angles around the three axes, in degrees.
 * @param attachmentOption Attachment switch. Behaviour when changed in isolation is not confirmed yet. Seen in the game: 0.
 * @param softPin Attachment switch. Behaviour when changed in isolation is not confirmed yet. Seen in the game: 0.
 * @param collisionEnabled True enables collision handling. False disables it. Seen in the game: 0.
 * @param attachmentMode Attachment switch. Behaviour when changed in isolation is not confirmed yet. Seen in the game: 0.
 * @param rotationOrder Euler rotation order, 0-5. Use the order used to produce the angles. Order 2 occurs with entity rotations. Seen in the game: 2.
 */
declare function AttachEntityToEntity(child: Entity, parent: Entity, boneIndex: number, offset: Place, rotation: Place, attachmentOption?: boolean, softPin?: boolean, collisionEnabled?: boolean, attachmentMode?: boolean, rotationOrder?: number): void;
/**
 * Requests an entity attachment to a compatible vehicle mount.
 * @param carrier Carrier vehicle equipped for this link.
 * @param otherEntity Other entity in the link.
 * @param mode Link mode to confirm.
 * @param pointKey Attachment point selector. Values not confirmed yet.
 * @param mountKey Mount key. Zero lets the engine choose.
 */
declare function AttachEntityToVehicleMount(carrier: Entity, otherEntity: Entity, mode: boolean, pointKey: number, mountKey: number): void;
/**
 * Updates a registration using a player-action identifier and a context value. The context format is not known yet.
 * @param actionId Identifier of the action being processed. Signed 32-bit input. Which values are valid is not known yet.
 * @param context Nonzero context reference to attach to the action.
 */
declare function AttachPlayerActionContext(actionId: number, context: number | string): void;
/**
 * Copies text from a managed text object into an action entry when the selector is nonzero. The entry also retains the supplied flags.
 * @param actionId Identifier of the action being processed. Unsigned integer input. Which values are valid is not known yet.
 * @param textObject Managed reference to localized text.
 * @param selector Nonzero key to attach to the text.
 * @param flags Options stored alongside the text.
 */
declare function AttachPlayerActionTextWithFlags(actionId: number, textObject: number | string, selector: number, flags: number): void;
/**
 * Requests a free carrier slot for the vehicle.
 * @param load Vehicle to carry.
 * @param carrier Carrier vehicle equipped for this link.
 * @param slotIndex Zero-based carrier slot, or -1 to search for one.
 */
declare function AttachVehicleToCarrierSlot(load: Entity, carrier: Entity, slotIndex: number): void;
/**
 * Attaches a volume to an entity using a translation and rotation.
 * @param volumeId Handle of an existing spatial volume.
 * @param entity World entity used as the target or attachment reference.
 * @param offset Translation in the local frame, in metres.
 * @param rotation Three rotation components. Their unit and rotation order are not confirmed yet.
 * @param rotationOrder Selector used when composing the three rotations. The mapping to axis orders is not confirmed yet. Seen in the game: 2.
 * @param attachOption Additional attach switch. What each state does is not known yet. Seen in the game: true.
 */
declare function AttachVolumeToEntity(volumeId: number, entity: Entity, offset: Place, rotation: Place, rotationOrder?: number, attachOption?: boolean): void;
/**
 * Reports whether music is currently playing.
 * @returns True if music is currently playing, otherwise false.
 */
declare function AudioIsMusicPlaying(): boolean;
/**
 * Appends a line break to the diagnostic log.
 */
declare function BacktraceLogNewLine(): void;
/**
 * Appends zero or one followed by a semicolon to the diagnostic log.
 * @param diagnosticFlag Boolean value to log.
 */
declare function BacktraceLogValueBool(diagnosticFlag: boolean): void;
/**
 * Appends a decimal number followed by a semicolon to the diagnostic log.
 * @param diagnosticValue Finite floating-point value to log.
 */
declare function BacktraceLogValueFloat(diagnosticValue: number): void;
/**
 * Appends three coordinates to the diagnostic log.
 * @param value Vector to log.
 */
declare function BacktraceLogValueVector(value: Place): void;
/**
 * Sets the version number used in script diagnostics.
 * @param version Integer version number.
 */
declare function BacktraceSetScriptLogVersion(version: number): void;
/**
 * Starts a high-quality photo capture.
 * @returns Boolean result of the capture request. Poll the capture status for completion.
 */
declare function BeginTakeHighQualityPhoto(): boolean;
/**
 * Starts a text to draw.
 * @param label STRING for a free text, or a key given to AddTextEntry.
 */
declare function BeginTextCommandDisplayText(label: string): void;
/**
 * Starts counting the lines of a text.
 * @param label STRING, a name given to AddTextEntry, or a label of the game.
 */
declare function BeginTextCommandGetNumberOfLinesForString(label: string): void;
/**
 * Starts the measure of a text. Set its font and size, add its words, then call EndTextCommandGetScreenWidthOfDisplayText.
 * @param label STRING, a name given to AddTextEntry, or a label of the game.
 */
declare function BeginTextCommandGetScreenWidthOfDisplayText(label: string): void;
/**
 * Checks whether a background script has a launch parameter.
 * @param scriptIndex Background script index in the active list.
 * @param paramKey 32-bit launch key. Check it against a known key.
 * @returns Checks whether a background script has a launch parameter.
 */
declare function BgDoesLaunchParamExist(scriptIndex: number, paramKey: Hash): boolean;
/**
 * Reads an integer launch parameter or returns zero if missing or incompatible.
 * @param scriptIndex Background script index in the active list.
 * @param paramKey 32-bit launch key. Check it against a known key.
 * @returns Reads an integer launch parameter or returns zero if missing or incompatible.
 */
declare function BgGetLaunchParamValue(scriptIndex: number, paramKey: Hash): number;
/**
 * Finds a background script by name hash and returns its index or -1.
 * @param scriptName Script name hash.
 * @returns Finds a background script by name hash and returns its index or -1.
 */
declare function BgGetScriptIdFromNameHash(scriptName: Hash): number;
/**
 * Resolves a world entity and updates its associations with an indexed entry.
 * @param targetId Valid draw target identifier.
 * @param entity Entity to resolve.
 */
declare function BindDrawTargetToEntity(targetId: number, entity: Entity): void;
/**
 * Places a marker on the map, with a style of the game.
 * @param styleHash Name of the style, or its key. Seen: blip_style_race_checkpoint, blip_style_race_finish, blip_style_activity_priority.
 * @param position Where the marker is placed.
 * @returns Number of the marker.
 */
declare function BlipAddForCoords(styleHash: Hash, position: Place): number;
/**
 * Creates a map marker attached to an entity. Returns zero if the entity cannot be resolved.
 * @param styleHash Name key of a map marker style. Seen in the game: 0xDB06A0D3, 0x811F9939, 0x977EADA5.
 * @param entity Live world entity whose state is queried or changed.
 * @param groupHash Group key used to label or look up an entity's attached marker. Seen in the game: 0xEA2BE367.
 * @param markerOption Additional integer passed when configuring an attached marker. Its meaning is not known yet. Seen in the game: 0.
 * @param attachmentData 16-byte block stored with the marker. The individual fields are unknown.
 * @param markerSwitch Switch forwarded to the marker or map operation. Its visual effect is not confirmed yet. Seen in the game: true.
 * @returns A handle for the new map marker.
 */
declare function BlipAddForEntity(styleHash: Hash, entity: Entity, groupHash?: Hash, markerOption?: number, attachmentData?: Uint8Array | string, markerSwitch?: boolean): number;
/**
 * Creates a circular blip with the selected style and returns its ID.
 * @param styleHash Blip style hash.
 * @param position World point to check.
 * @param radius Positive search radius.
 * @param option Option with an unknown effect.
 * @returns Creates a circular blip with the selected style and returns its ID.
 */
declare function BlipAddForRadiusWithOptions(styleHash: Hash, position: Place, radius: number, option?: boolean): number;
/**
 * Creates a marker from a map style and returns its handle.
 * @param styleHash The look, by its name or its hash: values.md has the 200 of them, for example "BLIP_STYLE_GARAGE" or "BLIP_STYLE_STORE_BAR".
 * @returns A handle for the new map marker.
 */
declare function BlipAddForStyle(styleHash: Hash): number;
/**
 * Creates a map marker for a volume. A volume that does not exist gives a zero handle.
 * @param styleHash Name key of a map marker style. Seen in the game: 0x3ED1133E.
 * @param volume Handle of a world volume, as returned by a volume creation call.
 * @param markerSwitch Switch forwarded to the marker or map operation. Its visual effect is not confirmed yet. Seen in the game: false.
 * @returns A handle for the new map marker.
 */
declare function BlipAddForVolume(styleHash: Hash, volume: number, markerSwitch: boolean): number;
/**
 * Creates a volume blip at the requested position and returns its ID.
 * @param styleHash Blip style hash.
 * @param volumeId Existing volume ID.
 * @param position World point to check.
 * @param firstOption First option, effect not confirmed yet.
 * @param secondOption Second option, effect not confirmed yet.
 * @returns Creates a volume blip at the requested position and returns its ID.
 */
declare function BlipAddForVolumeAtCoords(styleHash: Hash, volumeId: number, position: Place, firstOption?: boolean, secondOption?: boolean): number;
/**
 * Creates a blip for a volume with two options. Returns zero if the volume is missing.
 * @param styleHash Blip style key.
 * @param volumeId Volume supplying the shape.
 * @param firstOption First creation option, both states observed.
 * @param secondOption Second option, false in observed uses.
 * @returns Signed 32-bit integer. Processes two map selectors and two flags and returns a signed value used around blips.
 */
declare function BlipAddForVolumeWithOptions(styleHash: Hash, volumeId: number, firstOption?: boolean, secondOption?: boolean): number;
/**
 * Applies a visual modifier to a map marker. The result indicates that the marker was found.
 * @param blip Handle of a map marker, as returned when a marker is created.
 * @param modifierHash What it adds, by its name or its hash: values.md has the 117 of them, for example "BLIP_MODIFIER_LOCKED" (a padlock) or "BLIP_MODIFIER_COUNTER_7" (the number 7).
 * @returns True if the marker was found, including when it already had the modifier.
 */
declare function BlipAddModifier(blip: number, modifierHash: Hash): boolean;
/**
 * Adds a map style to the specified marker and reports the result.
 * @param blip Handle of a map marker, as returned when a marker is created.
 * @param styleHash Name key of a map marker style. Seen in the game: 0xBDB63CD4, 0x754DAF0A.
 * @returns True when the engine accepts the operation, otherwise false.
 */
declare function BlipAddStyle(blip: number, styleHash: Hash): boolean;
/**
 * Removes a visual modifier from the marker and reports the result.
 * @param blip Handle of a map marker, as returned when a marker is created.
 * @param modifierHash Name key of a map-marker modifier. Seen in the game: 0x9EA8A46C, 0x00000000, 0xB946AEF0, 0x9573EE81, 0x5CB9A684, 0x589CBAB2, 0xC45132D4, 0x72A03928, 0x23380028.
 * @returns The removal operation's boolean result. Zero selects a distinct reset path for an existing marker.
 */
declare function BlipRemoveModifier(blip: number, modifierHash: Hash): boolean;
/**
 * Selects the style used by a marker and reports acceptance.
 * @param blip Handle of a map marker, as returned when a marker is created.
 * @param styleHash Name key of a map marker style. Seen in the game: 0xC8A4C90E.
 * @returns True when the engine accepts the operation, otherwise false.
 */
declare function BlipSetStyle(blip: number, styleHash: Hash): boolean;
/**
 * Blocks the game's idle camera: the cinematic camera, with black bars, that starts when the player stays still.
 * @param blocked true keeps the game's idle camera from starting
 */
declare function BlockIdleCam(blocked: boolean): void;
/**
 * Blocks activation of the entity set in this interior and requests deactivation when first blocked.
 * @param interiorId Valid handle of a currently loaded interior.
 * @param setKey Key of the entity set to deactivate and block.
 */
declare function BlockInteriorEntitySet(interiorId: number, setKey: Hash): void;
/**
 * Controls whether the player can collect this pickup.
 * @param pickup Pickup record returned by creation. Its visible object can be retrieved separately.
 * @param blocked True suppresses the behaviour. False lifts the restriction.
 */
declare function BlockPickupFromPlayerCollection(pickup: Entity, blocked: boolean): void;
/**
 * Blocks the pickup light. With a direct object reference, unblocking also depends on its current light mode.
 * @param pickup World reference to the pickup object.
 * @param enabled True blocks the pickup light and false releases the block.
 */
declare function BlockPickupObjectLight(pickup: Entity, enabled: boolean): void;
/**
 * Requests breakage of every fragment bone of a destructible object.
 * @param object Handle of the world object. Fragment operations require a destructible object.
 */
declare function BreakAllObjectFragmentBones(object: Prop): void;
/**
 * Applies a glass-breaking effect to the entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @param impactPoint Most likely where the impact is. The reference frame is not confirmed yet.
 * @param impactScale Scalar forwarded with the impact. Its unit is not confirmed yet.
 * @param impactDirection Most likely which way the impact goes. The reference frame is not confirmed yet.
 * @param mode Glass effect mode. The available values are not confirmed yet.
 * @param effectOption True enables an additional context around the glass effect.
 */
declare function BreakEntityGlass(entity: Entity, impactPoint: Place, impactScale: number, impactDirection: Place, mode: number, effectOption?: boolean): void;
/**
 * Checks whether the protagonists' relationship is in breakdown. Returns false when relationship data is unavailable.
 * @returns True during relationship breakdown.
 */
declare function Breakdown(): boolean;
/**
 * Brakes a vehicle until it stops.
 * @param vehicle Number of the vehicle.
 * @param distance Over how many metres to brake.
 * @param duration How long to hold it stopped, in seconds as in the previous game (not measured)
 * @param controlVertical true also holds its vertical speed.
 * @param haltOption Unknown
 */
declare function BringVehicleToHalt(vehicle: Vehicle, distance: number, duration: number, controlVertical: boolean, haltOption?: boolean): void;
/**
 * Requests a controlled stop with a duration in milliseconds.
 * @param vehicle Vehicle to inspect or change.
 * @param distance Requested stopping distance.
 * @param durationMs Positive duration in milliseconds. The special value -1 is accepted.
 * @param controlVertical Likely controls vertical motion.
 * @param haltOption Unconfirmed braking option.
 */
declare function BringVehicleToHaltInMilliseconds(vehicle: Vehicle, distance: number, durationMs: number, controlVertical: boolean, haltOption?: boolean): void;
/**
 * Requests a controlled stop with a ped assigned to the maneuver.
 * @param vehicle Vehicle to inspect or change.
 * @param ped Ped to use.
 * @param distance Requested stopping distance.
 * @param durationMs Positive duration in milliseconds. The special value -1 is accepted.
 * @param controlVertical Likely controls vertical motion.
 * @param haltOption Unconfirmed braking option.
 * @param timing Timing value no greater than duration. Unit not confirmed yet.
 */
declare function BringVehicleToHaltWithPed(vehicle: Vehicle, ped: Ped, distance: number, durationMs: number, controlVertical: boolean, haltOption: boolean, timing: number): void;
/**
 * Checks whether the busy indicator is active.
 * @returns True if the busy indicator is active.
 */
declare function BusyspinnerIsOn(): boolean;
/**
 * Turns off the busy indicator.
 */
declare function BusyspinnerOff(): void;
/**
 * Turns the waiting sign of the game on, with this text.
 * @param text What is being waited for, 127 bytes at most.
 * @returns true when the game took it.
 */
declare function BusyspinnerSetText(text: string): boolean;
/**
 * Checks whether the tracked total including pending requests and additional vehicles would stay at or below one hundred.
 * @param extraVehicles Number of additional vehicles to allow for, from 0 to 100.
 * @returns Checks whether the tracked total including pending requests and additional vehicles would stay at or below one hundred.
 */
declare function CanCreateAdditionalVehicles(extraVehicles: number): boolean;
/**
 * Returns true if no owner is recognized or the owner's priority number is strictly above the threshold. Does not transfer ownership.
 * @param character Reference to the persistent character.
 * @param threshold Requested priority byte, smaller values take precedence.
 * @returns Boolean.
 */
declare function CanOverridePerscharOwnerPriority(character: Entity, threshold: number): boolean;
/**
 * Checks whether the first ped can hear the target ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param targetPed Other ped involved in the operation.
 * @returns true if the first ped can hear the target ped, otherwise false.
 */
declare function CanPedHearTargetPed(ped: Ped, targetPed: Ped): boolean;
/**
 * Checks whether a ped in combat can see its target.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param targetPed Other ped involved in the operation.
 * @returns true if a ped in combat can see its target, otherwise false.
 */
declare function CanPedInCombatSeeTarget(ped: Ped, targetPed: Ped): boolean;
/**
 * Returns the cached visibility result from the observing ped to the target ped.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param targetPed Ped targeted by the first character.
 * @returns The cached visibility result from the observing ped to the target ped.
 */
declare function CanPedSeePedCached(ped: Ped, targetPed: Ped): number;
/**
 * Checks whether there is room to spawn this train consist.
 * @param consistHash Name or hash of a train consist definition.
 * @returns true if there is room to spawn this train consist, otherwise false.
 */
declare function CanSpawnTrainConsist(consistHash: Hash): boolean;
/**
 * Checks whether the vehicle appears able to start.
 * @param vehicle Vehicle to inspect or change.
 * @returns Checks whether the vehicle appears able to start.
 */
declare function CanVehicleEngineStart(vehicle: Vehicle): boolean;
/**
 * Cancels pending police radio reports.
 */
declare function CancelAllPoliceReports(): void;
/**
 * Requests deferred cancellation of an audio entry when supported.
 * @param audioEntry Reserved audio entry index from 0 to 31.
 */
declare function CancelAudioDepotEntry(audioEntry: number): void;
/**
 * Marks the current event as cancelled.
 */
declare function CancelEvent(): void;
/**
 * Cancels a music event that was prepared and not started. It does not stop a music that plays.
 * @param eventHash The event given to PrepareMusicEvent.
 * @returns true when it was prepared, otherwise false.
 */
declare function CancelMusicEvent(eventHash: Hash): boolean;
/**
 * Closes the text being asked: UpdateOnscreenKeyboard then gives 2.
 */
declare function CancelOnscreenKeyboard(): void;
/**
 * Saves a vehicle configuration and returns its ID, or zero if rejected.
 * @param vehicle Vehicle to inspect or change.
 * @returns Saves a vehicle configuration and returns its ID, or zero if rejected.
 */
declare function CaptureVehicleConfiguration(vehicle: Vehicle): number;
/**
 * Checks whether the selected goal of a challenge is active.
 * @param challengeHash Key identifying the challenge definition. Seen in the game: 0x348D4BE2.
 * @param goalKey 32-bit goal selector within the challenge. An enumeration of valid goals is unavailable.
 * @returns True if the goal exists and is marked active.
 */
declare function ChalIsGoalActive(challengeHash: Hash, goalKey: number): boolean;
/**
 * Queues a change to another audio scene in the same set. The update may start the scene or stop the active scene if the key is missing.
 * @param sceneIndex Reserved scene index from 0 to 15.
 * @param sceneHash Key of the new scene in the same scene set.
 */
declare function ChangeAudioSceneInSet(sceneIndex: number, sceneHash: Hash): void;
/**
 * Applies a stamina change to the ped and returns a Boolean result.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param staminaDelta Signed change to stamina.
 * @returns true when a stamina component was found and the change was submitted.
 */
declare function ChangePedStamina(ped: Ped, staminaDelta: number): boolean;
/**
 * Transfers local control to an existing ped immediately.
 * @param player Accepted for compatibility. The local player is always used.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @returns true on success, false on failure.
 */
declare function ChangePlayerPed(player: number, ped: Ped): boolean;
/**
 * Transfers control of the player to the specified ped.
 * @param player Local player index. GetPlayerIndex() returns 0 in single-player.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @returns true if control was transferred to the requested ped, otherwise false.
 */
declare function ChangePlayerToPed(player: number, ped: Ped): boolean;
/**
 * Checks whether a story character switch is in progress.
 * @returns true if a story character switch is in progress, otherwise false.
 */
declare function CharacterIsSwitching(): boolean;
/**
 * Clears all transport seat preferences registered for the ped.
 * @param ped Character whose state or task is being inspected or changed.
 */
declare function ClearAllSeatPreferenceSlots(ped: Ped): void;
/**
 * Restores the ambient traffic density cap to 1.
 */
declare function ClearAmbientVehicleDensityLimit(): void;
/**
 * Clears selected classes of world objects within a radius.
 * @param center World-space location as x, y and z in metres.
 * @param radius Search or effect radius in metres, measured from the center. Seen in the game: 5, 300, 10, 20, 15, 99999, 1.0, 25, 3, 6, 1.5.
 * @param clearMask 64-bit selection mask for clearing. Individual object-class bits are not fully mapped. Common examples include 190580099, 5242889, 8, 1074004024, 56446395, 17408, 19456, 0x80004400, 391384825, 40, 190580107, 1.
 */
declare function ClearArea(center: Place, radius: number, clearMask: number | string): void;
/**
 * Clears what is attached to a map marker. The marker stays.
 * @param blip Number of the map marker.
 * @returns true when there was something to clear, otherwise false.
 */
declare function ClearBlip(blip: number): boolean;
/**
 * Clears the custom blip name.
 * @param blip Existing blip ID.
 */
declare function ClearBlipName(blip: number): void;
/**
 * Resolves a control in the selected input group and clears a pair of state words for its matching bindings. A binding with an absolute input magnitude of at least one millionth can also have a flag set. The duration is not confirmed yet.
 * @param controlGroup Input group for the control, such as 0 or 2.
 * @param controlHash Hash of the control whose binding state should be cleared.
 */
declare function ClearControlBindingState(controlGroup: number, controlHash: Hash): void;
/**
 * Clears the recorded conversation history.
 */
declare function ClearConversationHistory(): void;
/**
 * Lets a conversation say all its lines again.
 * @param conversation The conversation, by its name or its number in the game data.
 */
declare function ClearConversationHistoryForScriptedConversation(conversation: Hash): void;
/**
 * Clears the first eight action flags on the physical door.
 * @param doorId Full 64-bit door ID.
 */
declare function ClearDoorActionFlags(doorId: number | string): void;
/**
 * Ends SetDrawOrigin.
 */
declare function ClearDrawOrigin(): void;
/**
 * Clears the last recorded source of damage for the entity.
 * @param entity Current handle of the world entity to inspect or change.
 */
declare function ClearEntityLastDamageEntity(entity: Entity): void;
/**
 * Clears the override for the ped's idle facial animation.
 * @param ped Ped being examined or modified. Use a live ped handle.
 */
declare function ClearFacialIdleAnimOverride(ped: Ped): void;
/**
 * Removes eligible registrations for a progress flag. The result indicates that the key was found. Some registrations may remain.
 * @param flagHash Key of the progress flag to clear.
 * @returns Boolean result of the operation.
 */
declare function ClearFlowFlag(flagHash: Hash): boolean;
/**
 * Clears the script's explicit streaming focus.
 */
declare function ClearFocus(): void;
/**
 * Clears the scripted override on the gameplay camera.
 */
declare function ClearGameplayCamScriptState(): void;
/**
 * Removes the line of this resource and forgets its points.
 * @returns Nothing.
 */
declare function ClearGpsCustomRoute(): void;
/**
 * Removes the route of this resource and forgets its points.
 * @returns Nothing.
 */
declare function ClearGpsMultiRoute(): void;
/**
 * Releases the region selected for high-detail streaming.
 */
declare function ClearHdArea(): void;
/**
 * Empties an item set while retaining its handle.
 * @param itemSet Live set handle returned by CreateItemSet. Only destroy or clear a set you own.
 */
declare function ClearItemSet(itemSet: number): void;
/**
 * Removes the weather override and restores the controller's selected weather.
 */
declare function ClearOverrideWeather(): void;
/**
 * Restores the parked vehicle density cap to 1.
 */
declare function ClearParkedVehicleDensityLimit(): void;
/**
 * Clears the script-defined pause map center.
 */
declare function ClearPausemapCoords(): void;
/**
 * Clears blood damage from the ped's appearance.
 * @param ped Ped being examined or modified. Use a live ped handle.
 */
declare function ClearPedBloodDamage(ped: Ped): void;
/**
 * Clears visible blood damage from a body zone.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param zoneId Body zone selector for the damage or blood decals. Zone names are not confirmed yet.
 */
declare function ClearPedBloodDamageByZone(ped: Ped, zoneId: number): void;
/**
 * Clears the ped's stored buddy entry.
 * @param ped Current ped handle.
 */
declare function ClearPedBuddyKey(ped: Ped): void;
/**
 * Clears a ped component setting using selector 12.
 * @param ped Ped affected by the command.
 */
declare function ClearPedCombatBehaviourOverride(ped: Ped): void;
/**
 * Clears a combat style from the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param styleSlot Selector for the combat style. The slot meanings are not confirmed yet. Seen in the game: 1, 2.
 */
declare function ClearPedCombatStyle(ped: Ped, styleSlot: number): void;
/**
 * Clears a specific combat-style modifier.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param styleModHash Identifier of a combat-style modifier. Seen in the game: 0x64F125F6, 0x8DF59D30, 0xCD4C37E0.
 */
declare function ClearPedCombatStyleMod(ped: Ped, styleModHash: Hash): void;
/**
 * Clears damage decals selected by body zone and decal identifier.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param zoneId Body zone selector for the damage or blood decals. Zone names are not confirmed yet.
 * @param decalHash Decal selection key. The complete key list is not confirmed yet.
 */
declare function ClearPedDamageDecalByZone(ped: Ped, zoneId: number, decalHash: Hash): void;
/**
 * Gives the ped back the way of moving of its model, after SetPedDesiredLocoMotionType.
 * @param ped Handle of the target ped.
 */
declare function ClearPedDesiredLocoMotionType(ped: Ped): void;
/**
 * Clears accumulated environmental dirt from the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 */
declare function ClearPedEnvDirt(ped: Ped): void;
/**
 * Clears the character's last recorded weapon damage.
 * @param ped Character whose equipment or state is being inspected or changed.
 */
declare function ClearPedLastWeaponDamage(ped: Ped): void;
/**
 * Clears the facing override associated with the ped's movement.
 * @param ped Current ped handle.
 */
declare function ClearPedMoveFacingOverride(ped: Ped): void;
/**
 * Clears the ped's secondary task.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 */
declare function ClearPedSecondaryTask(ped: Ped): void;
/**
 * Cancels the ped's current tasks.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param clearOption Enables an additional cancellation path. The subset of behaviours affected is not confirmed yet. Accepts true or false.
 */
declare function ClearPedTasks(ped: Ped, clearOption?: boolean): void;
/**
 * Interrupts the ped's current tasks immediately.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param clearOption Enables an additional cancellation path. The subset of behaviours affected is not confirmed yet. Accepts true or false.
 * @param immediateOption Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function ClearPedTasksImmediately(ped: Ped, clearOption?: boolean, immediateOption?: boolean): void;
/**
 * Clears the ped's wetness effect.
 * @param ped Ped being examined or modified. Use a live ped handle.
 */
declare function ClearPedWetness(ped: Ped): void;
/**
 * Clears forced aiming at a point for the local player.
 * @param player Local player index. Use 0. Only the low byte is read.
 * @param clearTarget Selects how the previous target is cleared. The effect on the transition is not confirmed yet.
 */
declare function ClearPlayerForcedAimPosition(player: number, clearTarget: boolean): void;
/**
 * Clears the player's prompt overrides for one ped.
 * @param player Local player index. Use 0. Only the low byte is read.
 * @param ped Current ped handle.
 */
declare function ClearPlayerUiPromptOverridesForPed(player: number, ped: Ped): void;
/**
 * Clears the local character's wanted level.
 * @param playerPed Ped controlled by the player. Obtain it with PlayerPedId().
 */
declare function ClearPlayerWantedLevel(playerPed: Ped): void;
/**
 * Cancels a population countdown and clears the associated distance threshold.
 */
declare function ClearPopulationDistanceCountdown(): void;
/**
 * Clears a shared population threshold. One update path otherwise raises this field to the larger of its current value and the incoming threshold.
 */
declare function ClearPopulationThreshold(): void;
/**
 * Clears selected ragdoll blocking bits.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param flags Bit mask for this operation. The accepted combinations are only partially known.
 */
declare function ClearRagdollBlockingFlags(ped: Ped, flags: number): void;
/**
 * Resets the lower relationship-score bound to zero.
 */
declare function ClearRelationshipLowerBound(): void;
/**
 * Resets the upper relationship-score bound to 100 points.
 */
declare function ClearRelationshipUpperBound(): void;
/**
 * Clears the entity's room assignment.
 * @param entity Live world entity whose state is queried or changed.
 */
declare function ClearRoomForEntity(entity: Entity): void;
/**
 * Removes all points from the record.
 * @param recordId Record ID.
 */
declare function ClearScriptRecordPoints(recordId: number): void;
/**
 * Clears the selected stat reference.
 */
declare function ClearSelectedStatReference(): void;
/**
 * Releases a sequence. Its number is worth nothing afterwards.
 * @param sequenceId The number OpenSequenceTask gave.
 */
declare function ClearSequenceTask(sequenceId: number): void;
/**
 * Removes the setting for the given speech event type in the current context.
 * @param eventType Speech event type to remove, from one through ninety-six.
 */
declare function ClearSpeechEventOverride(eventType: number): void;
/**
 * Clears the time override used by some time-of-day calculations.
 */
declare function ClearTimeOfDayOverride(): void;
/**
 * Clears the active screen filter (a "timecycle modifier") and its transition state.
 */
declare function ClearTimecycleModifier(): void;
/**
 * Restores both traffic and parked vehicle density caps to 1.
 */
declare function ClearVehicleDensityLimits(): void;
/**
 * Removes the exclusive drivers set by SetVehicleExclusiveDriver: any ped may take the wheel again.
 * @param vehicle Vehicle whose exclusive drivers are removed.
 */
declare function ClearVehicleExclusiveDrivers(vehicle: Vehicle): void;
/**
 * Clears tasks assigned to the vehicle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 */
declare function ClearVehicleTasks(vehicle: Vehicle): void;
/**
 * Clears the vehicle's secondary tasks.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 */
declare function ClearVehicleTasksSecondary(vehicle: Vehicle): void;
/**
 * Clears the offset on the route the vehicle is playing back.
 * @param vehicle Vehicle to inspect or change.
 */
declare function ClearVehicleWaypointPlaybackOffset(vehicle: Vehicle): void;
/**
 * Clears the selected classes of objects inside a volume.
 * @param volume Handle of a world volume, as returned by a volume creation call.
 * @param clearMask 64-bit selection mask for clearing. Individual object-class bits are not fully mapped. Seen in the game: 190580107, 459015555, 56, 190579083, 0x81040008, 190580099, 1074004024, 0x81040000, 2.
 */
declare function ClearVolumeArea(volume: number, clearMask: number | string): void;
/**
 * Clears the volume's key collection while preserving the component's other collections.
 * @param volumeId ID of the volume whose collection is being cleared.
 */
declare function ClearVolumeEntries(volumeId: number): void;
/**
 * Releases persistent weather selection so the weather controller can advance.
 */
declare function ClearWeatherTypePersist(): void;
/**
 * Clears all codes from the specified world event group.
 * @param groupId World event group ID.
 */
declare function ClearWorldEventGroupCodes(groupId: number): void;
/**
 * Finishes recording the current task sequence.
 * @param sequenceId ID of a sequence recorded by the script. Use its returned ID.
 */
declare function CloseSequenceTask(sequenceId: number): void;
/**
 * Runs a spatial query around a point and uses the remaining capacity of the target set to limit each batch to at most 32 entries.
 * @param position Position supplied as three coordinates.
 * @param radius Search radius around the supplied point. The unit and accepted bounds are not known yet.
 * @param itemSetId Identifier of the destination set whose remaining capacity limits the query.
 */
declare function CollectNearbyItemsInSet(position: Place, radius: number, itemSetId: number): void;
/**
 * Collects items associated with the ped into a set, limited to 110 and the available space.
 * @param ped Ped affected by the command.
 * @param itemSet Existing set with capacity 256, at most 110 additions per call.
 */
declare function CollectPedItemsInSet(ped: Ped, itemSet: number): void;
/**
 * Counts collectables defined in a category or subcategory.
 * @param categoryHash Collectable category key, as returned by CollectableGetCategory.
 * @param subcategoryHash Use 0 for the category total. A nonzero subcategory key takes precedence over the category key. Seen in the game: 0x00000000.
 * @returns Total number of defined collectables in the selected category or subcategory. A missing category returns zero.
 */
declare function CollectableCategoryGetNumCollectables(categoryHash: Hash, subcategoryHash?: Hash): number;
/**
 * Counts finds for a collectable category or subcategory.
 * @param categoryHash Collectable category key, as returned by CollectableGetCategory. Seen in the game: 0x6F773578.
 * @param subcategoryHash Use 0 for the category total. A nonzero subcategory key takes precedence over the category key. Seen in the game: 0x00000000.
 * @returns Number found in the selected category or subcategory, or zero if it is missing.
 */
declare function CollectableCategoryGetNumFound(categoryHash: Hash, subcategoryHash?: Hash): number;
/**
 * Counts collectables handed in for a category or subcategory.
 * @param categoryHash Collectable category key, as returned by CollectableGetCategory.
 * @param subcategoryHash Use 0 for the category total. A nonzero subcategory key takes precedence over the category key.
 * @returns Number handed in for the selected category or subcategory. A missing entry returns zero.
 */
declare function CollectableCategoryGetNumTurnedIn(categoryHash: Hash, subcategoryHash?: Hash): number;
/**
 * Looks up the category of a collectable.
 * @param collectableHash Definition key of the individual collectable being queried or counted.
 * @returns The collectable category key, or 0 when the definition cannot be found.
 */
declare function CollectableGetCategory(collectableHash: Hash): number;
/**
 * Reads the found count for one collectable.
 * @param collectableHash Definition key of the individual collectable being queried or counted. Seen in the game: 0x459290FB, 0x53C7AD65, 0x252DBD4A.
 * @returns Number of finds for the specified collectable, or zero on a missing entry.
 */
declare function CollectableGetNumFound(collectableHash: Hash): number;
/**
 * Reads the handed-in count for one collectable.
 * @param collectableHash Definition key of the individual collectable being queried or counted.
 * @returns Number of instances handed in for this collectable, or zero if it is missing.
 */
declare function CollectableGetNumTurnedIn(collectableHash: Hash): number;
/**
 * Looks up the subcategory of a collectable.
 * @param collectableHash Definition key of the individual collectable being queried or counted.
 * @returns The subcategory key, or 0 when the definition cannot be found.
 */
declare function CollectableGetSubcategory(collectableHash: Hash): number;
/**
 * Increments the found count for one collectable.
 * @param collectableHash Definition key of the individual collectable being queried or counted.
 * @param amount Number of finds to add. The observed increment is 1. Effects of zero or negative amounts are unknown. Seen in the game: 1.
 */
declare function CollectableIncrementNumFound(collectableHash: Hash, amount: number): void;
/**
 * Computes a movement blend ratio for the requested maximum speed.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param speed Movement speed used by this calculation or simulated input. The unit is not confirmed yet.
 * @returns Movement blend ratio for the requested maximum speed.
 */
declare function ComputePedMoveBlendRatioForMaxSpeed(ped: Ped, speed: number): number;
/**
 * Tells your team that the player has read a warning.
 * @param id The number the `playerWarned` event gave.
 * @returns done (boolean) - false: this player got no warning under this number, or it is already confirmed.
 */
declare function ConfirmWarning(id: number): boolean;
/**
 * Copies selected fields from a source record into a destination record. Returns whether the source was found.
 * @param destinationId Identifier of the existing destination group.
 * @param sourceId Identifier of the source record to find.
 * @returns The outcome of the test described here.
 */
declare function CopyScriptRecordGroupSettings(destinationId: number, sourceId: number): boolean;
/**
 * Counts peds fighting the given target under the supplied filter.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param combatFlags Bit mask used to filter the combatants counted. Individual bit meanings are not confirmed yet. Seen in the game: 1, 8, 1049088, 536871424, 536871428, 620757508.
 * @returns Number of matching attackers. A missing target gives 0.
 */
declare function CountPedsInCombatWithTarget(ped: Ped, combatFlags: number): number;
/**
 * Counts peds in combat with the target using a filter and flags.
 * @param ped Target whose opponents should be counted.
 * @param filterKey Key required on each opponent. An unknown key yields a count of zero.
 * @param flags Additional counting flags.
 * @returns Signed 32-bit result.
 */
declare function CountPedsInCombatWithTargetByFilter(ped: Ped, filterKey: number, flags: number): number;
/**
 * Counts attackers targeting the ped within a sphere centred at the supplied coordinates.
 * @param ped Target of the combatants being counted. The search centre is supplied separately.
 * @param position World coordinates of the point, in metres.
 * @param radius Radius measured from the supplied centre, in metres. Seen in the game: 20, 80, 50.
 * @param combatFlags Bit mask used to filter the combatants counted. Individual bit meanings are not confirmed yet. Seen in the game: 0, 1, 620756992.
 * @returns Number of matching attackers in the sphere.
 */
declare function CountPedsInCombatWithTargetWithinRadius(ped: Ped, position: Place, radius: number, combatFlags: number): number;
/**
 * Counts record counters that have reached or exceeded their targets.
 * @param recordId Record ID.
 * @returns Counts record counters that have reached or exceeded their targets.
 */
declare function CountScriptRecordCountersAtTarget(recordId: number): number;
/**
 * Creates a protection volume and returns its handle, or -1 if creation is unavailable.
 * @param shapeHash 32-bit key selecting the volume's geometric primitive.
 * @param center World-space location as x, y and z in metres.
 * @param rotation Rotation about the three local axes, in degrees. The axis order is not confirmed yet.
 * @param scale Scale along the volume's three local axes. How each component maps to full or half extents depends on the shape.
 * @returns A handle for the newly created volume.
 */
declare function CreateAntiGriefVolume(shapeHash: Hash, center: Place, rotation: Place, scale: Place): number;
/**
 * Creates a script camera of the requested type.
 * @param cameraType Script camera type name or hash, e.g. "DEFAULT_SCRIPTED_CAMERA".
 * @param active true activates the camera, false leaves it inactive. Default is false.
 * @returns The integer handle of the new script camera.
 */
declare function CreateCamera(cameraType: Hash, active?: boolean): Cam;
/**
 * Creates a scripted camera with a given transform, field of view and initial activation state.
 * @param cameraType Camera class name or hash. DEFAULT_SCRIPTED_CAMERA has hash 0x019286A9.
 * @param position World position in metres, in x, y, z order.
 * @param rotation Euler rotation in degrees about x, y and z.
 * @param fov Initial field of view in degrees. Examples include 45° and 65°.
 * @param active Whether to activate the new camera immediately.
 * @param rotationOrder Euler axis-order selector. Mode 2 is used for script cameras.
 * @returns Camera handle. Check it with DoesCamExist before use.
 */
declare function CreateCameraWithParams(cameraType: Hash, position: Place, rotation: Place, fov: number, active: boolean, rotationOrder: number): Cam;
/**
 * Requests a footpath trail for an entity with the supplied trail settings.
 * @param entity Current handle of the world entity to inspect or change.
 * @param trailKey 32-bit trail definition selector. The identifier scheme is not confirmed yet.
 * @param trailOptionA Switch passed during trail creation. Its precise effect is not confirmed yet.
 * @param trailValueA Trail tuning scalar. Units and useful range are not confirmed yet.
 * @param trailValueB Trail tuning scalar. Units and useful range are not confirmed yet.
 * @param trailOptionB Switch passed during trail creation. Its precise effect is not confirmed yet.
 * @param trailValueC Trail tuning scalar. Units and useful range are not confirmed yet.
 * @param trailValueD Trail tuning scalar. Units and useful range are not confirmed yet.
 * @param trailValueE Trail tuning scalar. Units and useful range are not confirmed yet.
 * @param trailValueF Trail tuning scalar. Units and useful range are not confirmed yet.
 * @param trailOptionC Switch passed during trail creation. Its precise effect is not confirmed yet.
 * @param initialize Switch passed during trail creation. Its precise effect is not confirmed yet.
 * @returns True when trail creation reports success.
 */
declare function CreateFootpathTrail(entity: Entity, trailKey: number, trailOptionA: boolean, trailValueA: number, trailValueB: number, trailOptionB: boolean, trailValueC: number, trailValueD: number, trailValueE: number, trailValueF: number, trailOptionC: boolean, initialize: boolean): boolean;
/**
 * Looks up a guard-zone definition and attempts to instantiate it for the specified entity.
 * @param guardZoneHash Registered guard-zone definition to look up.
 * @param entity World entity being inspected or acted on. Use a current entity handle.
 * @returns True on successful zone creation, provisionally.
 */
declare function CreateGuardZoneForEntity(guardZoneHash: Hash, entity: Entity): boolean;
/**
 * Creates an inventory collection and returns its reserved slot. Returns minus one on failure. Release the slot when done.
 * @param inventoryId Inventory in which to create the collection.
 * @param filter Filter passed to collection creation.
 * @param index Minus one omits the mask, otherwise the low three bits select one bit.
 * @returns Signed 32-bit result.
 */
declare function CreateInventoryCollectionInSlot(inventoryId: number, filter: number, index: number): number;
/**
 * Creates an empty set, that a search fills.
 * @param cleanInvalid When true, counting the set compacts entries whose references have expired. Both modes are used.
 * @returns A new item-set handle. Check it with IsItemSetValid and release it with DestroyItemSet.
 */
declare function CreateItemSet(cleanInvalid: boolean): number;
/**
 * Creates a dispatch response at world coordinates. Returns the response identifier, or -1 on initial lookup failure.
 * @param playerPed Current player character, normally PlayerPedId().
 * @param position World-space position, in x, y, z order, in world units.
 * @param responseOption Response creation option passed with the position. Zero is attested. Its effect is not confirmed yet.
 * @param responseType Dispatch response selector passed to creation. Its enumeration is not confirmed yet.
 * @param combatProfile Name or key of the registered combat profile.
 * @param incidentKey Law incident lookup key for this player. Zero selects the current entry.
 * @param extraResponse True enables an additional response update after creation. Its gameplay effect is not confirmed yet.
 * @returns Dispatch response identifier, or -1 on initial lookup failure.
 */
declare function CreateLawDispatchResponseForCoords(playerPed: Ped, position: Place, responseOption: number, responseType: number, combatProfile: Hash, incidentKey: number, extraResponse: boolean): number;
/**
 * Hides matching model instances in a region.
 * @param position World position in metres, ordered x, y, z.
 * @param radius Nonnegative distance in metres.
 * @param modelId Model name, or its hash (GetHashKey).
 * @param hideOption Model-region option. Its effect across streaming or reload is not confirmed yet.
 * @param extraHideOption Model-region option. Its effect across streaming or reload is not confirmed yet.
 */
declare function CreateModelHide(position: Place, radius: number, modelId: Hash, hideOption?: boolean, extraHideOption?: boolean): void;
/**
 * Hides nearby instances of the model while keeping programmatically created objects visible.
 * @param position World position in metres, ordered x, y, z.
 * @param radius Nonnegative distance in metres.
 * @param modelId Model name, or its hash (GetHashKey).
 * @param hideOption Model-region option. Its effect across streaming or reload is not confirmed yet.
 */
declare function CreateModelHideExcludingScriptObjects(position: Place, radius: number, modelId: Hash, hideOption?: boolean): void;
/**
 * Substitutes one model for another within a region.
 * @param position World position in metres, ordered x, y, z.
 * @param radius Nonnegative distance in metres.
 * @param originalModel Full ID of the original model.
 * @param replacementModel Full ID of the replacement model.
 * @param swapOption Model-region option. Its effect across streaming or reload is not confirmed yet.
 */
declare function CreateModelSwap(position: Place, radius: number, originalModel: number | string, replacementModel: number | string, swapOption?: boolean): void;
/**
 * Creates a conversation of the game, the first step before making peds say it.
 * @param conversation The conversation, by its number in the game data.
 * @returns true when the conversation is created, false when it is refused (already there, or unknown).
 */
declare function CreateNewScriptedConversation(conversation: Hash): boolean;
/**
 * Creates a scripted speech request from the same object as PlayPedAmbientSpeechNative.
 * @param ped The speaking character.
 * @param speech What to say, and with which voice. Its fields are below. Bytes made with string.pack still work.
 * @returns The number of the speech request, to follow.
 */
declare function CreateNewScriptedPedAmbientSpeech(ped: Ped, speech: { /** The line to say, by its name ('buddy_ch1_warning_reply') or its code. The code is not the one of GetHashKey: give the name. */ line: string; /** The voice: 'Jason', 'Lucia', or the hash of another. */ voice: Hash; /** Which recording of that line; -1: the game chooses. */ variant?: number; /** How it is said: 'SPEECH_PARAMS_STANDARD', 'SPEECH_PARAMS_FORCE', 'SPEECH_PARAMS_ALLOW_REPEAT', 'SPEECH_PARAMS_FORCE_FRONTEND' (heard everywhere, like a radio) or, without it, 'SPEECH_PARAMS_BEAT'. */ profile?: Hash; /** A setting of the game, 0. */ mode?: number; /** Who it is said to. */ entity?: Entity; }): number;
/**
 * Creates an object.
 * @param model An object model of the game, its name or hash.
 * @param x X world coordinate. A vector3 can replace x, y and z.
 * @param y Y world coordinate.
 * @param z Z world coordinate of its pivot.
 * @param isNetwork On the client. true: every player sees it, and the function waits for the server's answer, a few images. false: it exists for this player only.
 * @returns The object, or 0 on failure (the reason in the F8 console).
 */
declare function CreateObject(model: Hash, at: Place, isNetwork?: boolean): Promise<Prop>;
declare function CreateObject(model: Hash, x: number, y: number, z: number, isNetwork?: boolean): Promise<Prop>;
/**
 * Creates an object.
 * @param model An object model of the game, its name or hash.
 * @param x X world coordinate. A vector3 can replace x, y and z.
 * @param y Y world coordinate.
 * @param z Z world coordinate of its pivot.
 * @param isNetwork On the client. true: every player sees it, and the function waits for the server's answer, a few images. false: it exists for this player only.
 * @returns The object, or 0 on failure (the reason in the F8 console).
 */
declare function CreateObjectNoOffset(model: Hash, at: Place, isNetwork?: boolean): Promise<Prop>;
declare function CreateObjectNoOffset(model: Hash, x: number, y: number, z: number, isNetwork?: boolean): Promise<Prop>;
/**
 * Creates a catalogue character and waits for its entity handle.
 * @param pedType Compatibility slot. The model determines the character's type. Use 0.
 * @param model Model name or signed/unsigned 32-bit hash from the appropriate catalogue.
 * @param x X world coordinate in metres. A vector3 can replace x, y and z.
 * @param y Y world coordinate in metres.
 * @param z Z world coordinate in metres.
 * @param heading Heading in degrees. One full turn is 360. Default is 0.
 * @param isNetwork On the client. true: every player sees it, and the function waits for the server's answer, a few images. false: it exists for this player only. In a server script, it changes nothing: every player sees it.
 * @param missionEntity No effect.
 * @returns Ped handle, or 0 on failure.
 */
declare function CreatePed(pedType: number, model: Hash, at: Place, heading?: number, isNetwork?: boolean, missionEntity?: boolean): Promise<Ped>;
declare function CreatePed(pedType: number, model: Hash, x: number, y: number, z: number, heading?: number, isNetwork?: boolean, missionEntity?: boolean): Promise<Ped>;
/**
 * Takes a studio picture of a character: head and shoulders, in the clothes they wear, on a transparent background.
 * @param ped The character: the player, or anyone the player's game knows.
 * @param expression 'serious', 'friendly', 'neutral' or 'aggressive'.
 * @returns The number of the portrait, for DrawPedPortrait and DeletePedPortrait. 0 when it could not be made, the console says why.
 */
declare function CreatePedPortrait(ped: Ped, expression?: string): Promise<number>;
/**
 * Obtains a persistent-character record from its definition for the calling script.
 * @param characterHash Identity of a persistent-character definition. GetPerscharInfoHash reads it from a record. Seen in the game: Player_Jason (0x072B3FF4), 0xECDE033B.
 * @returns Persistent-character handle, or 0 if no record is available to this script.
 */
declare function CreatePersistentCharacter(characterHash: Hash): Perschar;
/**
 * Creates a pickup at a world position and returns its reference.
 * @param pickupType What to pick up, by its name or its hash: pickups.md has the 768 of them, for example "PICKUP_HEALTH_STANDARD".
 * @param position World position in metres, ordered x, y, z.
 * @param pickupFlags Creation flags. The low bit is cleared before the request. Seen in the game: 10.
 * @param quantity Nonnegative values enable the pickup's value setup branch. The unit depends on the pickup. Seen in the game: 1.
 * @param scriptCheck Requests a check on the calling context.
 * @param modelId Model name, or its hash (GetHashKey).
 * @param pickupOption Additional integer pickup setting. Zero leaves the corresponding optional branch inactive. Seen in the game: 0.
 * @param pickupValue Scalar stored on the new pickup. Its unit is not confirmed yet. Seen in the game: 0.
 * @param relatedEntity Optional related entity for creation, or 0 for an empty reference.
 * @param pickupMode Additional integer pickup setting. Zero leaves the corresponding optional branch inactive. Seen in the game: 0.
 * @returns Pickup reference, or 0 if creation fails.
 */
declare function CreatePickup(pickupType: Hash, position: Place, pickupFlags: number, quantity: number, scriptCheck: boolean, modelId: Hash, pickupOption: number, pickupValue: number, relatedEntity: Entity, pickupMode: number): Entity;
/**
 * Creates a scenario point of the requested type at a world position.
 * @param requestedPoint Optional point identity. Pass 0 to request a new point. An already registered identity is rejected.
 * @param scenarioHash 32-bit identifier of a scenario type. Seen in the game: 0xA98783F1, 604595446, 878747052.
 * @param position World position in x, y, z order.
 * @param heading Target heading in the game's angular convention, in degrees.
 * @param range Range setting for this task. Special negative values may be task-specific. Seen in the game: -1, 0.
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @returns The new scenario-point reference.
 */
declare function CreateScenarioPointHash(requestedPoint: ScenarioPoint, scenarioHash: Hash, position: Place, heading: number, range: number, optionA?: boolean): ScenarioPoint;
/**
 * Creates a scenario point attached to an entity.
 * @param parentEntity Entity to which the point is attached.
 * @param requestedPoint Optional point identity. Pass 0 to request a new point. An already registered identity is rejected.
 * @param scenarioHash 32-bit identifier of a scenario type. Seen in the game: 681208293.
 * @param offset Offset relative to the reference entity along its axes.
 * @param heading Target heading in the game's angular convention, in degrees.
 * @param range Range setting for this task. Special negative values may be task-specific. Seen in the game: 0.
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @returns The new scenario-point reference.
 */
declare function CreateScenarioPointHashAttachedToEntity(parentEntity: Entity, requestedPoint: ScenarioPoint, scenarioHash: Hash, offset: Place, heading: number, range: number, optionA?: boolean): ScenarioPoint;
/**
 * Creates a script record using a registered schema and returns its identifier. The spare slot is ignored.
 * @param schemaKey Key of the record schema. 32-bit identifier for the lookup. Seen in the game: 0x87B92255.
 * @returns Unsigned 32-bit result.
 */
declare function CreateScriptRecord(schemaKey: Hash): number;
/**
 * Creates a conversation with a second key and the default variant. An existing conversation is accepted if the current thread already owns it.
 * @param conversationId Conversation identifier to create.
 * @param key Explicit secondary creation key.
 * @returns Boolean result of the test.
 */
declare function CreateScriptedConversationWithKey(conversationId: number, key: number): boolean;
/**
 * Looks up the creation key and requests the conversation with the selected variant. A missing key causes failure.
 * @param conversationId Identifier used to look up the creation key.
 * @param variant Creation variant, zero for the default.
 * @returns Boolean result of the test.
 */
declare function CreateScriptedConversationWithVariant(conversationId: number, variant: number): boolean;
/**
 * Creates a sound from a loaded sound set.
 * @param soundSetId Index returned by RequestSoundSet.
 * @param soundNameHash The sound's name in the set, or its hash.
 * @param creation Optional. Its fields are below. Bytes made with string.pack still work.
 * @returns The sound's index, 0 to 99, or -1. A name the set does not have gives an index too: DoesSoundSetHaveSound tells.
 */
declare function CreateSound(soundSetId: number, soundNameHash: Hash, creation?: { /** An entity the sound belongs to. */ entity?: Entity; /** 0 reuses a sound already made, 1 replaces it, 2 takes a new one. */ policy?: number; }): number;
/**
 * Allocates a point for measuring visibility. Release it with DestroyTrackedPoint.
 * @returns Visibility tracking handle to update, query and release.
 */
declare function CreateTrackedPoint(): number;
/**
 * Creates a catalogue vehicle at world coordinates and waits for its entity handle.
 * @param model Model name or signed/unsigned 32-bit hash from the appropriate catalogue.
 * @param x X world coordinate in metres. A vector3 can replace x, y and z.
 * @param y Y world coordinate in metres.
 * @param z Z world coordinate in metres.
 * @param heading Heading in degrees. One full turn is 360. Default is 0.
 * @param isNetwork On the client. true: every player sees it, and the function waits for the server's answer, a few images. false: it exists for this player only. In a server script, it changes nothing: every player sees it.
 * @param missionEntity No effect.
 * @param preparation Optional: a preparation of the game (its name or hash, for example cypher_gellhornracers_filler_preset), the vehicle as the game prepares it. Load the model first.
 * @returns Vehicle handle, or 0 on failure.
 */
declare function CreateVehicle(model: Hash, at: Place, heading?: number, isNetwork?: boolean, missionEntity?: boolean, preparation?: Hash): Promise<Vehicle>;
declare function CreateVehicle(model: Hash, x: number, y: number, z: number, heading?: number, isNetwork?: boolean, missionEntity?: boolean, preparation?: Hash): Promise<Vehicle>;
/**
 * Enables carrier mounts if the model meets the requirements.
 * @param carrier Carrier vehicle equipped for this link.
 */
declare function CreateVehicleMountsForCompatibleModel(carrier: Entity): void;
/**
 * Creates an empty aggregate volume and returns its handle.
 * @returns A handle for the newly created volume.
 */
declare function CreateVolumeAggregate(): number;
/**
 * Creates a volume from its shape and transform and returns its handle.
 * @param shapeHash Volume shape key. Known examples are volBox (0x9FDE1AC6), volSphere (0xE63A0D71) and volCylinder (0x27ACC35B).
 * @param center World-space location as x, y and z in metres.
 * @param rotation Rotation about the three local axes, in degrees. The axis order is not confirmed yet.
 * @param scale Positive x, y and z shape dimensions. Their interpretation as full or half extents depends on the primitive.
 * @returns A handle for the newly created volume.
 */
declare function CreateVolumeByHash(shapeHash: Hash, center: Place, rotation: Place, scale: Place): number;
/**
 * Lays a weapon in the world, built with the pieces you name: a wall of weapons, a shop, a prize.
 * @param weapon Name or hash of the weapon, from GetModelCatalog("weapons").
 * @param x X world coordinate. A vector3 can replace x, y and z.
 * @param y Y world coordinate.
 * @param z Z world coordinate of its pivot.
 * @param components Names or hashes of the pieces it is built with, 40 at most: GetWeaponComponents lists them. The slots they do not take keep their original piece. A list with a piece of the slot frame, like that of a preset, is the whole weapon. Without a list: the original pieces.
 * @returns The object, or 0 on failure (the reason in the F8 console).
 */
declare function CreateWeaponObject(weapon: Hash, at: Place, components?: Hash[]): Promise<Prop>;
declare function CreateWeaponObject(weapon: Hash, x: number, y: number, z: number, components?: Hash[]): Promise<Prop>;
/**
 * Applies the handcuffed state to the ped.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 */
declare function CuffPed(ped: Ped): void;
/**
 * Applies damage to the indexed fragment of the object.
 * @param object Handle of the world object. Fragment operations require a destructible object.
 * @param fragmentIndex Zero-based model fragment index, below the model's fragment count. 65535 is excluded.
 */
declare function DamageObjectFragmentByIndex(object: Prop, fragmentIndex: number): void;
/**
 * Creates a Boolean child entry in a UI data container.
 * @param parent Handle of the parent UI data container.
 * @param entryHash Name or 32-bit hash of the child within its parent.
 * @param initialValue Initial Boolean. The observed initializations use false.
 * @returns Handle of the newly created UI data entry.
 */
declare function DatabindingAddDataBoolByHash(parent: number, entryHash: Hash, initialValue: boolean): number;
/**
 * Creates a named child container under an existing UI data container.
 * @param parent Handle of the parent UI data container.
 * @param entryHash Name or 32-bit hash of the child within its parent.
 * @returns Handle of the newly created UI data entry.
 */
declare function DatabindingAddDataContainerByHash(parent: number, entryHash: Hash): number;
/**
 * Creates a child UI data container under a parent identified by path.
 * @param entryHash Name or 32-bit hash of the child within its parent.
 * @returns Handle of the newly created UI data entry.
 */
declare function DatabindingAddDataContainerFromPathByHash(entryHash: Hash): number;
/**
 * Creates a numeric UI data entry under a parent using the field key and an initial floating-point value.
 * @param parentId Parent container for the new entry.
 * @param fieldKey Hash of the field to create.
 * @param initialValue Initial field value.
 * @returns A value of type uint32.
 */
declare function DatabindingAddDataFloatByHash(parentId: number, fieldKey: Hash, initialValue: number): number;
/**
 * Creates a signed-integer child entry in a UI data container.
 * @param parent Handle of the parent UI data container.
 * @param entryHash Name or 32-bit hash of the child within its parent.
 * @param initialValue Initial signed integer. Examples include 0, 5, 63 and 1000.
 * @returns Handle of the newly created UI data entry.
 */
declare function DatabindingAddDataIntByHash(parent: number, entryHash: Hash, initialValue: number): number;
/**
 * Reads a Boolean UI data entry.
 * @param entry Handle of an existing UI data entry of the required type.
 * @returns Boolean stored in the entry.
 */
declare function DatabindingReadDataBool(entry: number): boolean;
/**
 * Reads a signed integer from a UI data entry.
 * @param entry Handle of an existing UI data entry of the required type.
 * @returns Signed integer stored in the UI entry.
 */
declare function DatabindingReadInt(entry: number): number;
/**
 * Removes a UI data entry from its container.
 * @param entry Handle of an existing UI data entry of the required type.
 */
declare function DatabindingRemoveDataEntry(entry: number): void;
/**
 * Writes a Boolean to a UI data entry.
 * @param entry Handle of an existing UI data entry of the required type.
 * @param value The new value: true or false.
 */
declare function DatabindingWriteDataBool(entry: number, value: boolean): void;
/**
 * Writes a floating-point value to a UI data entry.
 * @param entry Handle of an existing UI data entry of the required type.
 * @param value New value stored in the entry. Its unit belongs to the UI field. Seen in the game: 1.
 */
declare function DatabindingWriteDataFloat(entry: number, value: number): void;
/**
 * Writes a signed integer to a UI data entry.
 * @param entry Handle of an existing UI data entry of the required type.
 * @param value New value stored in the entry. Its unit belongs to the UI field. Seen in the game: 1, 2, 4, 6, 63, 600.
 */
declare function DatabindingWriteDataInt(entry: number, value: number): void;
/**
 * Deactivates the named slow-motion audio mode.
 * @param modeHash Name key of a slow-motion audio mode.
 */
declare function DeactivateAudioSlowmoMode(modeHash: Hash): void;
/**
 * Takes a set of furniture, walls or things out of an interior, on the same frame.
 * @param interior Number of the interior, from GetInteriorAtCoords.
 * @param setHash The set, by its name or its hash: interior-sets.md has the 5,111 of them.
 * @param updateOption Role unknown: leave true.
 */
declare function DeactivateInteriorEntitySet(interior: number, setHash: Hash, updateOption?: boolean): void;
/**
 * Deactivates scenario points around a world position.
 * @param center World position at the center of the affected area.
 * @param extent Distance applied along each axis in world units. The selection shape is not confirmed yet.
 */
declare function DeactivateScenarioPointsInArea(center: Place, extent: number): void;
/**
 * Deactivates the scenario points inside a volume.
 * @param volume Integer handle identifying an existing volume.
 */
declare function DeactivateScenarioPointsInVolume(volume: number): void;
/**
 * Tests whether the entity has a value for the decorator key.
 * @param entity Current handle of the world entity to inspect or change.
 * @param key 32-bit decorator key. Use the same key for registration, lookup and storage.
 * @returns True if the entity has a value for the decorator key.
 */
declare function DecorExistOn(entity: Entity, key: Hash): boolean;
/**
 * Tests whether the boolean stored on the entity is true.
 * @param entity Current handle of the world entity to inspect or change.
 * @param key 32-bit decorator key. Use the same key for registration, lookup and storage.
 * @returns True if the boolean stored on the entity is true.
 */
declare function DecorGetBool(entity: Entity, key: Hash): boolean;
/**
 * Reads an entity property used as a comparison key. Returns zero on failure.
 * @param entity Entity holding the property.
 * @param key Decorator key to read.
 * @returns Signed 32-bit integer. Looks up a property using a 16-byte reference and a code and returns a signed integer.
 */
declare function DecorGetHash(entity: Entity, key: Hash): number;
/**
 * Returns the signed integer stored under the key.
 * @param entity Current handle of the world entity to inspect or change.
 * @param key 32-bit decorator key. Use the same key for registration, lookup and storage.
 * @returns The signed integer stored under the key.
 */
declare function DecorGetInt(entity: Entity, key: Hash): number;
/**
 * Reads a long integer property attached to an entity. Returns zero when unavailable.
 * @param entity Entity whose component or state is accessed.
 * @param propertyKey 32-bit key. The complete list is not known yet.
 * @returns Reads a keyed 64-bit property from the entity's associated record, returning zero if unavailable.
 */
declare function DecorGetLong(entity: Entity, propertyKey: Hash): number | string;
/**
 * Tests whether the decorator key is registered with the requested type.
 * @param key 32-bit decorator key. Use the same key for registration, lookup and storage.
 * @param decorType Decorator type code. 2 is boolean, 3 a signed 32-bit integer, 4 an encoded 32-bit string value, and 7 a 64-bit value used for flags. Seen in the game: 3, 2.
 * @returns True if the decorator key is registered with the requested type.
 */
declare function DecorIsRegisteredAsType(key: Hash, decorType: number): boolean;
/**
 * Compares a decorator code with the expected value. Check existence before testing zero.
 * @param entity Entity holding the decorator.
 * @param key Decorator key.
 * @param expected Expected value for comparison.
 * @returns Boolean.
 */
declare function DecorMatchesHash(entity: Entity, key: Hash, expected: Hash): boolean;
/**
 * Registers a decorator key and its value type while registration is open.
 * @param key 32-bit decorator key. Use the same key for registration, lookup and storage.
 * @param decorType Decorator type code. 2 is boolean, 3 a signed 32-bit integer, 4 an encoded 32-bit string value, and 7 a 64-bit value used for flags. Seen in the game: 2, 3, 4, 7.
 */
declare function DecorRegister(key: Hash, decorType: number): void;
/**
 * Removes the decorator value from this entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @param key 32-bit decorator key. Use the same key for registration, lookup and storage.
 * @returns True if removal reports success.
 */
declare function DecorRemove(entity: Entity, key: Hash): boolean;
/**
 * Stores a boolean on the entity under the registered key.
 * @param entity Current handle of the world entity to inspect or change.
 * @param key 32-bit decorator key. Use the same key for registration, lookup and storage.
 * @param boolValue Boolean value to store, true or false. Seen in the game: 1, 0.
 * @returns True if the entity resolves for writing. Read the key back to confirm storage.
 */
declare function DecorSetBool(entity: Entity, key: Hash, boolValue: boolean): boolean;
/**
 * Stores a signed integer on this entity under the registered key.
 * @param entity Current handle of the world entity to inspect or change.
 * @param key 32-bit decorator key. Use the same key for registration, lookup and storage.
 * @param intValue Signed 32-bit value to store. Seen in the game: 0, 1, 159516293.
 * @returns True if the entity resolves for writing. Read the key back to confirm storage.
 */
declare function DecorSetInt(entity: Entity, key: Hash, intValue: number): boolean;
/**
 * Passes a 64-bit value to an entity decorator. The return value does not guarantee storage.
 * @param entity Entity holding the decorator.
 * @param key Property key.
 * @param value Wide value passed to the manager.
 * @returns What this boolean says is not known yet: true does not prove that the value was stored.
 */
declare function DecorSetLong(entity: Entity, key: Hash, value: number | string): boolean;
/**
 * Stores an encoded string identifier under a decorator key.
 * @param entity Current handle of the world entity to inspect or change.
 * @param key 32-bit decorator key. Use the same key for registration, lookup and storage.
 * @param stringId Encoded 32-bit string value. The encoding required for arbitrary text is not confirmed yet.
 * @returns True if the entity resolves for writing. Check the key separately to confirm storage.
 */
declare function DecorSetString(entity: Entity, key: Hash, stringId: number): boolean;
/**
 * Removes trains eligible for deletion under the game's exclusion rules.
 */
declare function DeleteAllTrains(): void;
/**
 * Removes an entity created by a resource: a character, a vehicle or an object, each by the game's own path. Never the player's character.
 * @param entity The entity to remove. The layer passes it by reference, as the game expects.
 */
declare function DeleteEntity(entity: Entity): void;
/**
 * Removes the specified entity from the world.
 * @param entity World entity to inspect or modify.
 */
declare function DeleteEntity2(entity: Entity): void;
/**
 * Releases the indicated incident.
 * @param incident Identifier of an existing game incident.
 */
declare function DeleteIncident(incident: number): void;
/**
 * Removes an object from the world.
 * @param object The object to remove.
 */
declare function DeleteObject(object: Prop): void;
/**
 * Removes a ped from the world.
 * @param ped The ped to remove.
 */
declare function DeletePed(ped: Ped): void;
/**
 * Gives a portrait back: its place is free for another one.
 * @param portrait The number CreatePedPortrait gave.
 */
declare function DeletePedPortrait(portrait: number): void;
/**
 * Releases ownership of a persistent character if its owner is still valid. The record may remain after the call.
 * @param perschar Persistent-character record, obtained by looking up a character definition or converting a ped.
 */
declare function DeletePerschar(perschar: Perschar): void;
/**
 * Removes the supplied prop set.
 * @param propSet Reference of the instantiated prop set.
 * @param deleteOption True takes the things away at once
 */
declare function DeletePropSet(propSet: Entity, deleteOption?: boolean): void;
/**
 * Deletes a key from the resource's persistent store.
 * @param key Key name within the current store or metadata collection.
 */
declare function DeleteResourceKvp(key: string): void;
/**
 * Deletes a key from the resource's persistent store. Alias of DeleteResourceKvp.
 * @param key Key name within the current store or metadata collection.
 */
declare function DeleteResourceKvpNoSync(key: string): void;
/**
 * Removes a vehicle from the world.
 * @param vehicle The vehicle to remove.
 */
declare function DeleteVehicle(vehicle: Vehicle): void;
/**
 * Releases the specified volume from the script's volume registry.
 * @param volume Handle of a world volume, as returned by a volume creation call.
 */
declare function DeleteVolume(volume: number): void;
/**
 * Requests removal of a world-event instance.
 * @param worldEvent World-event instance handle including its generation.
 */
declare function DeleteWorldEventInstance(worldEvent: number): void;
/**
 * Destroys a script camera.
 * @param cam Integer camera handle returned by CreateCamera.
 * @param scriptHostCam Destruction mode for the script host. false is used for a camera created by the caller. The true case is not confirmed yet. Default is false.
 */
declare function DestroyCam(cam: Cam, scriptHostCam?: boolean): void;
/**
 * Destroys a set of entities, once it is read.
 * @param itemSet Live set handle returned by CreateItemSet. Only destroy or clear a set you own.
 */
declare function DestroyItemSet(itemSet: number): void;
/**
 * Releases a visibility tracking point allocated by the script.
 * @param point Tracking handle returned by CreateTrackedPoint.
 */
declare function DestroyTrackedPoint(point: number): void;
/**
 * Detaches a scripted camera from its attachment target.
 * @param camera Live scripted camera handle obtained from camera creation.
 */
declare function DetachCam(camera: Cam): void;
/**
 * Detaches an entity that can be carried.
 * @param entity World entity used as the target or attachment reference.
 * @param detachOption Additional detach switch. What each state does is not known yet. Seen in the game: false.
 */
declare function DetachCarriableEntity(entity: Entity, detachOption?: boolean): void;
/**
 * Detaches the combat behaviour point from its entity.
 * @param behaviourKey Combat behaviour key.
 */
declare function DetachCombatBehaviourFromEntity(behaviourKey: Hash): void;
/**
 * Detaches the child from its parent and applies the release options.
 * @param entity Current handle of the world entity to inspect or change.
 * @param dynamic True requests dynamic behaviour. False clears it. Seen in the game: 0, 1.
 * @param collisionEnabled True enables collision handling. False disables it. Seen in the game: 1.
 */
declare function DetachEntity(entity: Entity, dynamic: boolean, collisionEnabled?: boolean): void;
/**
 * Requests release only if this entity is linked to the specified vehicle.
 * @param vehicle Vehicle to inspect or change.
 * @param otherEntity Other entity in the link.
 */
declare function DetachLinkedEntityFromVehicle(vehicle: Vehicle, otherEntity: Entity): void;
/**
 * Requests release of the vehicle from its carrier slot.
 * @param load Vehicle to carry.
 */
declare function DetachVehicleFromCarrierSlot(load: Entity): void;
/**
 * Detaches a volume from an entity.
 * @param volumeId Handle of an existing spatial volume.
 * @param entity World entity used as the target or attachment reference.
 */
declare function DetachVolumeFromEntity(volumeId: number, entity: Entity): void;
/**
 * Requests suspension of ambient road traffic for the caller.
 * @param immediate True also triggers an immediate road population update.
 * @param secondRoadOption Additional switch stored with the request. The affected category is unknown.
 */
declare function DisableAmbientRoadPopulation(immediate: boolean, secondRoadOption?: boolean): void;
/**
 * Suppresses an input action for the current frame.
 * @param controlGroup The control group: 0 for the player, 2 for the menus.
 * @param actionHash The control, by its name.
 * @param disableRelatedActions false cuts this control alone. true also consumes the key itself: every control on that key is cut, and nothing can read it any more.
 */
declare function DisableControlAction(controlGroup: number, actionHash: Hash, disableRelatedActions: boolean): void;
/**
 * Disables the entity-mask rendering effect.
 */
declare function DisableEntitymask(): void;
/**
 * Controls suppression of distant artificial lights.
 * @param disabled True suppresses distant artificial lighting and false allows it.
 */
declare function DisableFarArtificialLights(disabled: boolean): void;
/**
 * Keeps the player from opening the pause menu of the game during this tick. Call it every tick for as long as you need it.
 */
declare function DisableFrontendThisFrame(): void;
/**
 * Disables health recovery for the ped.
 * @param ped Current ped handle.
 */
declare function DisablePedHealthRecharge(ped: Ped): void;
/**
 * Disables the ped's injured-on-ground behaviour.
 * @param ped Ped being examined or modified. Use a live ped handle.
 */
declare function DisablePedInjuredOnGroundBehaviour(ped: Ped): void;
/**
 * Enables or suppresses the ped's pain sounds.
 * @param ped Ped whose speech, audio or path state is used. Supply a live ped handle.
 * @param disabled True applies the named audio suppression. False lifts it. Seen in the game: false, true.
 */
declare function DisablePedPainAudio(ped: Ped, disabled: boolean): void;
/**
 * Requests firing suppression for the current player.
 */
declare function DisablePlayerFiring(): void;
/**
 * Disables a player interaction focus preset.
 * @param player Local player index returned by GetPlayerIndex().
 * @param presetHash Identifier of the preset appropriate to this action.
 */
declare function DisablePlayerInteractiveFocusPreset(player: number, presetHash: Hash): void;
/**
 * Disables weapon selection for the ped with additional restrictions.
 * @param ped Ped to use.
 * @param selectionOption Option for the disable request. Its effect is not confirmed yet.
 * @param options Restriction flags. Start with zero.
 */
declare function DisableWeaponSelection(ped: Ped, selectionOption?: boolean, options?: number): void;
/**
 * Requests dismissal of the credits on a match and returns whether the key matched.
 * @param key 32-bit key to compare.
 * @returns Requests dismissal of the credits on a match and returns whether the key matched.
 */
declare function DismissCreditsIfMatching(key: number): boolean;
/**
 * Asks the player for a text.
 * @param p0 Read and ignored.
 * @param title A name given to AddTextEntry. Without a text of that name, Macca writes "Enter a text".
 * @param p2 Read and ignored.
 * @param defaultText The text already written.
 * @param concat1 Added to defaultText.
 * @param concat2 Added to defaultText.
 * @param concat3 Added to defaultText.
 * @param maxLength Characters at most, up to 1,000.
 */
declare function DisplayOnscreenKeyboard(p0: number, title: string, p2: string, defaultText: string, concat1: string, concat2: string, concat3: string, maxLength: number): void;
/**
 * Asks the player for a text.
 * @param p0 Read and ignored.
 * @param title A name given to AddTextEntry. Without a text of that name, Macca writes "Enter a text".
 * @param p2 Read and ignored.
 * @param defaultText The text already written.
 * @param concat1 Added to defaultText.
 * @param concat2 Added to defaultText.
 * @param concat3 Added to defaultText.
 * @param concat4 Added to defaultText.
 * @param concat5 Added to defaultText.
 * @param concat6 Added to defaultText.
 * @param concat7 Added to defaultText.
 * @param maxLength Characters at most, up to 1,000.
 */
declare function DisplayOnscreenKeyboardWithLongerInitialString(p0: number, title: string, p2: string, defaultText: string, concat1: string, concat2: string, concat3: string, concat4: string, concat5: string, concat6: string, concat7: string, maxLength: number): void;
/**
 * Shows or hides the minimap.
 * @param shown false hides the minimap (component 34) until DisplayRadar(true) or the resource stops
 */
declare function DisplayRadar(shown: boolean): void;
/**
 * Checks whether the record has counters and all reset values meet their targets.
 * @param recordId Record ID.
 * @returns Checks whether the record has counters and all reset values meet their targets.
 */
declare function DoAllScriptRecordResetValuesMeetTargets(recordId: number): boolean;
/**
 * Checks whether an animation dictionary is registered.
 * @param dictHash Name key of an animation dictionary.
 * @returns True if an animation dictionary is registered, otherwise false.
 */
declare function DoesAnimDictExist(dictHash: Hash): boolean;
/**
 * Tells whether a map marker exists.
 * @param blip Number of the map marker.
 * @returns true while the marker exists, false once it is removed.
 */
declare function DoesBlipExist(blip: number): boolean;
/**
 * Checks whether the script camera handle identifies an existing camera.
 * @param cam Integer camera handle returned by CreateCamera.
 * @returns true if the script camera handle identifies an existing camera, otherwise false.
 */
declare function DoesCamExist(cam: Cam): boolean;
/**
 * Checks whether a collectable category contains an entry for the given key.
 * @param categoryId Category key to inspect.
 * @param itemId Key of the item to find in the category.
 * @returns True when the documented test succeeds, otherwise false.
 */
declare function DoesCollectableCategoryContainItem(categoryId: number, itemId: number): boolean;
/**
 * Checks whether a combat behaviour can be resolved by key.
 * @param behaviourKey Combat behaviour key.
 * @returns Checks whether a combat behaviour can be resolved by key.
 */
declare function DoesCombatBehaviourExist(behaviourKey: Hash): boolean;
/**
 * Tests whether the entity belongs to the calling script.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the entity belongs to the calling script.
 */
declare function DoesEntityBelongToThisScript(entity: Entity): boolean;
/**
 * Checks whether the reference still identifies an entity in the world.
 * @param entity World entity to inspect or modify.
 * @returns true if the reference still identifies an entity in the world, otherwise false.
 */
declare function DoesEntityExist(entity: Entity): boolean;
/**
 * Tests whether the entity has a drawable representation.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the entity has a drawable representation.
 */
declare function DoesEntityHaveDrawable(entity: Entity): boolean;
/**
 * Tests whether the entity has a physics representation.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the entity has a physics representation.
 */
declare function DoesEntityHavePhysics(entity: Entity): boolean;
/**
 * Tests whether the entity has every requested bit among the low 60 bits of the mask. An invalid entity gives false.
 * @param entity Handle of the target entity.
 * @param mask Bit mask used to select the requested flags.
 * @returns Boolean. Tests whether the entity has every requested bit among the low 60 bits of the mask.
 */
declare function DoesEntityMatchFlagMask(entity: Entity, mask: number | string): boolean;
/**
 * Checks whether the specified ped group exists.
 * @param group Ped group handle, such as the result of GetPedGroupIndex.
 * @returns true if the specified ped group exists, otherwise false.
 */
declare function DoesGroupExist(group: Group): boolean;
/**
 * Checks the search range option of an active incident.
 * @param incidentId Incident identifier.
 * @param override True bypasses an initial exclusion check. The incident must still be active.
 * @returns The outcome of the test described here.
 */
declare function DoesIncidentUseAlternateSearchRange(incidentId: number, override: boolean): boolean;
/**
 * Checks whether the inventory identifier resolves to an inventory.
 * @param inventoryId Inventory ID from InventoryGetInventoryIdFromPed. -1 denotes an unavailable inventory.
 * @returns true if the inventory identifier resolves to an inventory, otherwise false.
 */
declare function DoesInventoryExist(inventoryId: number): boolean;
/**
 * Checks whether an item record resolves in the specified scope. Only the low eight bits of the scope are passed on.
 * @param scope Scope selector narrowed to eight bits.
 * @param itemKey Key of the item definition.
 * @returns Boolean. Checks whether an item record resolves in the specified scope.
 */
declare function DoesItemDefinitionExistInScope(scope: number, itemKey: number): boolean;
/**
 * Checks whether the indexed item resolves to a base object.
 * @param item Script item index. Use an item obtained from an indexed item query.
 * @returns True if the indexed item resolves to a base object, otherwise false.
 */
declare function DoesItemHaveValidBase(item: number): boolean;
/**
 * Checks whether a navigation blocking object still exists.
 * @param obstacle Handle returned for a navigation blocking object.
 * @returns True if a navigation blocking object still exists, otherwise false.
 */
declare function DoesNavmeshBlockingObjectExist(obstacle: number): boolean;
/**
 * Checks whether the handle resolves to a live world object.
 * @param object World object to check.
 * @returns Checks whether the handle resolves to a live world object.
 */
declare function DoesObjectExist(object: Entity): boolean;
/**
 * Tells whether an object of a model is near a place, those of the map included.
 * @param position The centre, in the world.
 * @param radius How far around it, in metres.
 * @param modelId Model name, or its hash (GetHashKey).
 * @param requireComponent Leave it at false: true leaves out a few objects.
 * @returns true when an object of this model is there.
 */
declare function DoesObjectOfTypeExistAtCoords(position: Place, radius: number, modelId: Hash, requireComponent: boolean): boolean;
/**
 * Checks whether a looped particle effect still exists.
 * @param effect Handle of a particle effect created by the script.
 * @returns True if a looped particle effect still exists.
 */
declare function DoesParticleFxLoopedExist(effect: number): boolean;
/**
 * Checks up to six entries associated with the ped for a matching type.
 * @param ped Current ped handle.
 * @param linkedType Type code to match exactly.
 * @returns Checks up to six entries associated with the ped for a matching type.
 */
declare function DoesPedHaveEntryOfType(ped: Ped, linkedType: number): boolean;
/**
 * Checks whether any ped wetness zone has a positive value.
 * @param ped Current ped handle.
 * @returns Checks whether any ped wetness zone has a positive value.
 */
declare function DoesPedHaveWetZones(ped: Ped): boolean;
/**
 * Checks whether the target matches any selected tracking category for the ped. An empty mask returns false.
 * @param ped Current ped handle.
 * @param targetPed A different live target ped.
 * @param trackerMask 64-bit mask. Only categories 0 through 50 are checked.
 * @param trackerOption Option passed to each category check. Try false first.
 * @returns Checks whether the target matches any selected tracking category for the ped. An empty mask returns false.
 */
declare function DoesPedMatchAnyTrackerCategory(ped: Ped, targetPed: Ped, trackerMask: number | string, trackerOption?: boolean): boolean;
/**
 * Tests the ped against an identifier. A low 16-bit value of 65535 fails the test.
 * @param ped Handle of the target ped.
 * @param requestId Request token whose low sixteen bits must differ from 65535.
 * @returns Boolean. Tests the ped against an identifier.
 */
declare function DoesPedMatchRequest(ped: Ped, requestId: number): boolean;
/**
 * Checks whether the value recorded by a ped task matches the supplied code.
 * @param ped Handle of the target ped.
 * @param code Expected code on the ped's task.
 * @returns Boolean. Checks whether the value recorded by a ped task matches the supplied code.
 */
declare function DoesPedTaskCodeMatch(ped: Ped, code: number): boolean;
/**
 * Tests the ped's associated vehicle against a category. Some checks also depend on the ped.
 * @param ped Current ped handle.
 * @param transportTest Criterion from 0 through 8. Value 6 restricts the check to type 1.
 * @returns Tests the ped's associated vehicle against a category. Some checks also depend on the ped.
 */
declare function DoesPedVehicleMatchCategory(ped: Ped, transportTest: number): boolean;
/**
 * Checks whether the character value meets the entry threshold. A signed adjustment may apply before comparison.
 * @param characterKey Key used to look up the persistent character. Unsigned integer input. Which values are valid is not known yet.
 * @param entryKey Lookup key of the entry. Unsigned integer input. Which values are valid is not known yet.
 * @returns Boolean result of the test.
 */
declare function DoesPerscharMeetEntryThreshold(characterKey: Hash, entryKey: number): boolean;
/**
 * Checks both parts of the persistent character's owner identity against a context identifier and an 8-bit tag.
 * @param character Live persistent-character reference.
 * @param contextId Identifier for the owning context.
 * @param ownerTag Owner tag from 0 through 255.
 * @returns Boolean result of the operation.
 */
declare function DoesPerscharOwnerMatch(character: Entity, contextId: number, ownerTag: number): boolean;
/**
 * Tests whether the pickup record exists.
 * @param pickup Pickup record returned by creation. Its visible object can be retrieved separately.
 * @returns True if the pickup record exists.
 */
declare function DoesPickupExist(pickup: Pickup): boolean;
/**
 * Tests whether the world object associated with the pickup still exists.
 * @param pickup Pickup record returned by creation. Its visible object can be retrieved separately.
 * @returns True if the world object associated with the pickup still exists.
 */
declare function DoesPickupObjectExist(pickup: Pickup): boolean;
/**
 * Checks whether the ID still refers to a player action. Does not check whether it can be used now.
 * @param actionId Player action ID.
 * @returns Checks whether the ID still refers to a player action. Does not check whether it can be used now.
 */
declare function DoesPlayerActionExist(actionId: number): boolean;
/**
 * Compares the current train with the local player's metro reference. Returns the fallback if comparison is unavailable.
 * @param metroFallback Return value when comparison is unavailable.
 * @returns Compares the current train with the local player's metro reference. Returns the fallback if comparison is unavailable.
 */
declare function DoesPlayerMatchMetroTrain(metroFallback: boolean): boolean;
/**
 * Reports whether the player's current vehicle has radio support.
 * @returns True if the player's current vehicle has radio support, otherwise false.
 */
declare function DoesPlayerVehHaveRadio(): boolean;
/**
 * Checks whether the named scenario group exists.
 * @param groupHash Name or hash of the desired group.
 * @returns true if the named scenario group exists, otherwise false.
 */
declare function DoesScenarioGroupExistHash(groupHash: Hash): boolean;
/**
 * Checks whether the scenario point still exists.
 * @param scenarioPoint Opaque reference returned by a scenario-point lookup. Keep the complete reference.
 * @returns true if the scenario point still exists, otherwise false.
 */
declare function DoesScenarioPointExist(scenarioPoint: ScenarioPoint): boolean;
/**
 * Tests whether the supplied entry key occurs in the specified group's list.
 * @param groupKey Group key to look up.
 * @param entryKey Entry key to find in the group.
 * @returns Boolean result of the test.
 */
declare function DoesScriptEventGroupContainEntry(groupKey: Hash, entryKey: number): boolean;
/**
 * Searches a record's list of 32-bit values for a match.
 * @param recordId Identifier used to locate the record.
 * @param value 32-bit integer. Which values are valid is not known yet.
 * @returns The outcome of the test described here.
 */
declare function DoesScriptRecordContainValue(recordId: number, value: number): boolean;
/**
 * Checks whether this record contains the counter, even if its value is zero.
 * @param recordId Record ID.
 * @param counterKey Hash of the counter in this record.
 * @returns Checks whether this record contains the counter, even if its value is zero.
 */
declare function DoesScriptRecordCounterExist(recordId: number, counterKey: Hash): boolean;
/**
 * Checks whether the counter's reset value meets its target. Returns false if the counter or definition is missing.
 * @param recordId Record ID.
 * @param counterKey Hash of the counter in this record.
 * @returns Checks whether the counter's reset value meets its target. Returns false if the counter or definition is missing.
 */
declare function DoesScriptRecordCounterResetValueMeetTarget(recordId: number, counterKey: Hash): boolean;
/**
 * Checks whether the game has a script program registered under this name or hash.
 * @param scriptHash Registered game script program name or hash.
 * @returns true if the game has a script program registered under this name or hash, otherwise false.
 */
declare function DoesScriptWithNameHashExist(scriptHash: Hash): boolean;
/**
 * Tells whether a sound set holds a sound name.
 * @param soundSetId Index returned by RequestSoundSet.
 * @param soundNameHash Hash of a sound name, in lower case.
 * @returns True if the set holds this sound.
 */
declare function DoesSoundSetHaveSound(soundSetId: number, soundNameHash: Hash): boolean;
/**
 * Tells whether the game has a dictionary of pictures of this name.
 * @param dictionary Name of a dictionary of pictures, for example 'blips' (the icons of the map), or its number as a text. The names: pictures.md.
 * @returns true when the game has this dictionary.
 */
declare function DoesStreamedTxdExist(dictionary: Hash): boolean;
/**
 * Tells whether a text of the game exists.
 * @param label The text, by the name of its label or its hash.
 * @returns True if the game has this text.
 */
declare function DoesTextLabelExist(label: Hash): boolean;
/**
 * Checks whether the vehicle is registered for a stuck or rollover check.
 * @param vehicle Vehicle to inspect or change.
 * @returns Checks whether the vehicle is registered for a stuck or rollover check.
 */
declare function DoesVehicleHaveStuckVehicleCheck(vehicle: Vehicle): boolean;
/**
 * Checks that the fixed preset is active and matches the supplied model.
 * @param modelId Model name, or its hash (GetHashKey).
 * @param presetHash Key of a fixed preset compatible with the model.
 * @returns True when the documented test succeeds, otherwise false.
 */
declare function DoesVehiclePresetMatchModel(modelId: Hash, presetHash: Hash): boolean;
/**
 * Checks that the recipe is active and matches the supplied model.
 * @param modelId Model name, or its hash (GetHashKey).
 * @param recipeHash Key of the recipe to check.
 * @returns True when the documented test succeeds, otherwise false.
 */
declare function DoesVehicleRecipeMatchModel(modelId: Hash, recipeHash: Hash): boolean;
/**
 * Checks for a registered volume. The invalid handle -1 returns false.
 * @param volume Handle of a world volume, as returned by a volume creation call.
 * @returns True for a registered volume. An invalid handle, including -1, gives false.
 */
declare function DoesVolumeExist(volume: number): boolean;
/**
 * Checks whether a world-event handle still resolves.
 * @param worldEvent World-event instance handle including its generation.
 * @returns True for a live instance.
 */
declare function DoesWorldEventInstanceExist(worldEvent: number): boolean;
/**
 * Clears what a script has set on a door: it is free again.
 * @param doorId The door, as GetDoorIdFromHash gives it.
 * @param primary Which of the two sets of settings to clear, as given to DoorSystemSetDoorState.
 */
declare function DoorSystemClearDoorState(doorId: number | string, primary: boolean): void;
/**
 * Clears the door's player-forced-open state.
 * @param doorId 64-bit identifier for a door-system entry. Preserve the identifier returned by the door lookup.
 */
declare function DoorSystemClearForcedOpenPlayer(doorId: number | string): void;
/**
 * Shuts a door at once.
 * @param doorId The door, as GetDoorIdFromHash gives it.
 * @param option false in the game.
 * @param mode 0 in the game.
 */
declare function DoorSystemForceShut(doorId: number | string, option: boolean, mode: number): void;
/**
 * Says whether a door is locked.
 * @param doorId The door, as GetDoorIdFromHash gives it.
 * @returns true if the door is locked, by a script or by the game itself.
 */
declare function DoorSystemGetIsLocked(doorId: number | string): boolean;
/**
 * Tests whether the door system has loaded physics for the specified door.
 * @param doorId 64-bit identifier for a door-system entry. Preserve the identifier returned by the door lookup.
 * @returns True if the door system has loaded physics for the specified door.
 */
declare function DoorSystemGetIsPhysicsLoaded(doorId: number | string): boolean;
/**
 * Says whether a door keeps someone out.
 * @param doorId The door, as GetDoorIdFromHash gives it.
 * @returns true if one of the settings that keep someone out is set: the lock, or one of those that stop only a part of the peds.
 */
declare function DoorSystemGetIsRestricted(doorId: number | string): boolean;
/**
 * Gives how far a door is open.
 * @param doorId The door, as GetDoorIdFromHash gives it.
 * @returns From -1.0 (wide open on one side) to 1.0 (on the other); close to 0.0 when closed.
 */
declare function DoorSystemGetOpenRatio(doorId: number | string): number;
/**
 * Changes the settings of a door, the lock first.
 * @param doorId The door, as GetDoorIdFromHash gives it.
 * @param primary true or false: a door has two sets of settings, and each one is cleared on its own by DoorSystemClearDoorState.
 * @param mask The settings to change, one bit each: 1 is the lock.
 * @param values Their new values, on the same bits: 1 to lock, 0 to free.
 * @param option 0 in the game.
 */
declare function DoorSystemSetDoorState(doorId: number | string, primary: boolean, mask: number, values: number, option: number): void;
/**
 * Opens or closes a door by as much as you say. A locked door does not move.
 * @param doorId The door, as GetDoorIdFromHash gives it.
 * @param ratio 1.0: wide open. 0.5: half open. 0.0: closed. -1.0: wide open on the other side.
 * @param immediately true: at once. false: the door swings.
 * @param mode 0 or 2 in the game.
 */
declare function DoorSystemSetOpenRatio(doorId: number | string, ratio: number, immediately: boolean, mode: number): void;
/**
 * Draws a filled box in the world, for this frame.
 * @param x1 X of a corner.
 * @param y1 Y of a corner.
 * @param z1 Z of a corner.
 * @param x2 X of the opposite corner.
 * @param y2 Y of the opposite corner.
 * @param z2 Z of the opposite corner.
 * @param r Red, 0 to 255.
 * @param g Green, 0 to 255.
 * @param b Blue, 0 to 255.
 * @param a Opacity, 0 to 255.
 */
declare function DrawBox(x1: number, y1: number, z1: number, x2: number, y2: number, z2: number, r: number, g: number, b: number, a: number): void;
/**
 * Draws a point light at a world position for the current frame.
 * @param position World position in metres, in x, y, z order.
 * @param red Red intensity in byte units, 0-255.
 * @param green Green intensity in byte units, 0-255.
 * @param blue Blue intensity in byte units, 0-255.
 * @param range Light radius in world metres.
 * @param intensity Brightness or contribution multiplier for the selected effect. An upper limit is not confirmed yet. Seen in the game: 1.
 */
declare function DrawLightWithRange(position: Place, red: number, green: number, blue: number, range: number, intensity: number): void;
/**
 * Draws a line in the world, for this frame.
 * @param x1 X of the start.
 * @param y1 Y of the start.
 * @param z1 Z of the start.
 * @param x2 X of the end.
 * @param y2 Y of the end.
 * @param z2 Z of the end.
 * @param r Red, 0 to 255.
 * @param g Green, 0 to 255.
 * @param b Blue, 0 to 255.
 * @param a Opacity, 0 to 255.
 */
declare function DrawLine(x1: number, y1: number, z1: number, x2: number, y2: number, z2: number, r: number, g: number, b: number, a: number): void;
/**
 * Draws a marker of the game in the world, for this frame.
 * @param type The shape, by its name: MARKERTYPE_ARROW (an arrow), MARKERTYPE_CYLINDER (a cylinder that fades upwards) or MARKERTYPE_RING (a flat ring).
 * @param posX X of the place. A vector3 can replace three numbers, here and below.
 * @param posY Y of the place.
 * @param posZ Z of the foot of the marker.
 * @param dirX Where it points
 * @param dirY Y of the direction.
 * @param dirZ Z of the direction.
 * @param rotX Rotation around X, in degrees.
 * @param rotY Rotation around Y, in degrees.
 * @param rotZ Rotation around Z, in degrees.
 * @param scaleX Width in metres, 1.0 by default.
 * @param scaleY Depth in metres.
 * @param scaleZ Height in metres.
 * @param red Red, 0 to 255.
 * @param green Green, 0 to 255.
 * @param blue Blue, 0 to 255.
 * @param alpha Opacity, 0 to 255.
 * @param bobUpAndDown true: it goes up and down.
 * @param faceCamera true: it turns to the camera.
 * @param unused Nothing.
 * @param rotate true: it spins.
 * @returns true when it is drawn. false when the game has no such shape, or when this frame already has 128 markers.
 */
declare function DrawMarker(type: Hash, posX: number, posY: number, posZ: number, dirX: number, dirY: number, dirZ: number, rotX: number, rotY: number, rotZ: number, scaleX: number, scaleY: number, scaleZ: number, red: number, green: number, blue: number, alpha: number, bobUpAndDown?: boolean, faceCamera?: boolean, unused?: number, rotate?: boolean): boolean;
/**
 * Draws a portrait on the screen, for this frame.
 * @param portrait The number CreatePedPortrait gave.
 * @param x The middle of the picture across the screen, 0 to 1.
 * @param y The middle of the picture down the screen, 0 to 1.
 * @param width Its width, as a part of the screen. For a square, the height divided by GetAspectRatio().
 * @param height Its height, as a part of the screen.
 * @param alpha Opacity, 0 to 255.
 * @returns true when it is drawn. false when this portrait does not exist, or no longer.
 */
declare function DrawPedPortrait(portrait: number, x: number, y: number, width: number, height: number, alpha?: number): boolean;
/**
 * Draws a filled triangle in the world, for this frame, in one colour or fading from corner to corner.
 * @param x1 X of the first corner.
 * @param y1 Y of the first corner.
 * @param z1 Z of the first corner.
 * @param x2 X of the second corner.
 * @param y2 Y of the second corner.
 * @param z2 Z of the second corner.
 * @param x3 X of the third corner.
 * @param y3 Y of the third corner.
 * @param z3 Z of the third corner.
 * @param r Red, 0 to 255.
 * @param g Green, 0 to 255.
 * @param b Blue, 0 to 255.
 * @param a Opacity, 0 to 255.
 * @param r2 Red of the second corner.
 * @param g2 Green of the second corner.
 * @param b2 Blue of the second corner.
 * @param a2 Opacity of the second corner.
 * @param r3 Red of the third corner.
 * @param g3 Green of the third corner.
 * @param b3 Blue of the third corner.
 * @param a3 Opacity of the third corner.
 */
declare function DrawPoly(x1: number, y1: number, z1: number, x2: number, y2: number, z2: number, x3: number, y3: number, z3: number, r: number, g: number, b: number, a: number, r2?: number, g2?: number, b2?: number, a2?: number, r3?: number, g3?: number, b3?: number, a3?: number): void;
/**
 * Draws a rectangle on the screen: plain, or filled with a movie of the game, which DrawBinkMovie does in the previous game.
 * @param renderTargetSlot -1 for a plain rectangle, or the number of a movie, from SetBinkMovie, to show it.
 * @param x Horizontal centre in target-relative coordinates, conventionally 0-1 from left to right.
 * @param y Vertical centre in target-relative coordinates, conventionally 0-1 from top to bottom.
 * @param width Horizontal size in target-relative units. A value of 1 spans the target width.
 * @param height Vertical size in target-relative units. A value of 1 spans the target height.
 * @param heading In-plane rotation angle in degrees.
 * @param red Red intensity in byte units, 0-255.
 * @param green Green intensity in byte units, 0-255.
 * @param blue Blue intensity in byte units, 0-255.
 * @param alphaByte Opacity in byte units, 0 transparent and 255 opaque.
 */
declare function DrawRectRt(renderTargetSlot: number, x: number, y: number, width: number, height: number, heading: number, red: number, green: number, blue: number, alphaByte: number): void;
/**
 * Draws a ball in the world, for this frame.
 * @param x X world coordinate.
 * @param y Y world coordinate.
 * @param z Z world coordinate.
 * @param radius Radius in metres.
 * @param r Red, 0 to 255.
 * @param g Green, 0 to 255.
 * @param b Blue, 0 to 255.
 * @param opacity From 0 (invisible) to 1.
 */
declare function DrawSphere(x: number, y: number, z: number, radius: number, r: number, g: number, b: number, opacity: number): void;
/**
 * Draws a texture region with 64-bit identifiers and an explicit alpha scaling mode.
 * @param textureHash Identifier of the texture within its dictionary. Preserve the declared bit width.
 * @param dictionary Name of a dictionary of pictures, for example 'blips' (the icons of the map), or its number as a text. The names: pictures.md.
 * @param x Horizontal centre in target-relative coordinates, conventionally 0-1 from left to right.
 * @param y Vertical centre in target-relative coordinates, conventionally 0-1 from top to bottom.
 * @param width Horizontal size in target-relative units. A value of 1 spans the target width.
 * @param height Vertical size in target-relative units. A value of 1 spans the target height.
 * @param heading In-plane rotation angle in degrees.
 * @param red Red intensity in byte units, 0-255.
 * @param green Green intensity in byte units, 0-255.
 * @param blue Blue intensity in byte units, 0-255.
 * @param alphaByte Opacity in byte units, 0 transparent and 255 opaque.
 * @param alphaScaleMode Use 0 for unscaled alpha. Modes 1 and 2 multiply it by two different display factors. Other values follow the unscaled path.
 * @param u1 Horizontal texture coordinate at the first corner, normally 0-1.
 * @param v1 Vertical texture coordinate at the first corner, normally 0-1.
 * @param u2 Horizontal texture coordinate at the opposite corner, normally 0-1.
 * @param v2 Vertical texture coordinate at the opposite corner, normally 0-1.
 */
declare function DrawSpriteAlphaModeUv(textureHash: number | string, dictionary: Hash, x: number, y: number, width: number, height: number, heading: number, red: number, green: number, blue: number, alphaByte: number, alphaScaleMode: number, u1: number, v1: number, u2: number, v2: number): void;
/**
 * Draws a texture region using 64-bit texture and dictionary identifiers.
 * @param textureHash Identifier of the texture within its dictionary. Preserve the declared bit width.
 * @param dictionary Name of a dictionary of pictures, for example 'blips' (the icons of the map), or its number as a text. The names: pictures.md.
 * @param x Horizontal centre in target-relative coordinates, conventionally 0-1 from left to right.
 * @param y Vertical centre in target-relative coordinates, conventionally 0-1 from top to bottom.
 * @param width Horizontal size in target-relative units. A value of 1 spans the target width.
 * @param height Vertical size in target-relative units. A value of 1 spans the target height.
 * @param heading In-plane rotation angle in degrees.
 * @param red Red intensity in byte units, 0-255.
 * @param green Green intensity in byte units, 0-255.
 * @param blue Blue intensity in byte units, 0-255.
 * @param alphaByte Opacity in byte units, 0 transparent and 255 opaque.
 * @param u1 Horizontal texture coordinate at the first corner, normally 0-1.
 * @param v1 Vertical texture coordinate at the first corner, normally 0-1.
 * @param u2 Horizontal texture coordinate at the opposite corner, normally 0-1.
 * @param v2 Vertical texture coordinate at the opposite corner, normally 0-1.
 */
declare function DrawSpriteHash64Uv(textureHash: number | string, dictionary: Hash, x: number, y: number, width: number, height: number, heading: number, red: number, green: number, blue: number, alphaByte: number, u1: number, v1: number, u2: number, v2: number): void;
/**
 * Draws a picture of the game on the screen, for one frame.
 * @param dictionary Name of a dictionary of pictures, for example 'blips' (the icons of the map), or its number as a text. The names: pictures.md.
 * @param texture Name of the picture, for example 'blip_car'.
 * @param x Centre of the picture, from 0 (left) to 1 (right).
 * @param y Centre of the picture, from 0 (top) to 1 (bottom).
 * @param width Part of the width of the screen.
 * @param height Part of the height of the screen.
 * @param heading Turn, in degrees.
 * @param red From 0 to 255. The colour multiplies the one of the picture: a white picture takes it.
 * @param green From 0 to 255.
 * @param blue From 0 to 255.
 * @param alphaByte From 0 (cannot be seen) to 255.
 * @param u1 Part of the picture to show, left edge: 0 for the whole picture.
 * @param v1 Top edge: 0.
 * @param u2 Right edge: 1.
 * @param v2 Bottom edge: 1.
 */
declare function DrawSpriteUv(dictionary: Hash, texture: Hash, x: number, y: number, width: number, height: number, heading: number, red: number, green: number, blue: number, alphaByte: number, u1: number, v1: number, u2: number, v2: number): void;
/**
 * The old name of EndTextCommandDisplayText.
 * @param x Across the screen, from 0 (left) to 1 (right).
 * @param y Down the screen, from 0 (top) to 1 (bottom).
 */
declare function DrawText(x: number, y: number): void;
/**
 * Releases the calling game script's ambient road population suppression.
 */
declare function EnableAmbientRoadPopulation(): void;
/**
 * Enables the specified input action.
 * @param controlGroup Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route.
 * @param controlHash Input action name or its 32-bit hash, for example input_look_lr for the horizontal look axis.
 */
declare function EnableControlAction(controlGroup: number, controlHash: Hash): void;
/**
 * Allows or stops the police backup sent to the player.
 * @param playerPed Current player character, normally PlayerPedId().
 * @param enabled false: no police backup is sent to this player
 */
declare function EnableDispatchLaw2(playerPed: Ped, enabled: boolean): void;
/**
 * Enables selected door actions in one mask.
 * @param doorId Full 64-bit door ID.
 * @param flags Combination of supported flags in the low 37 bits.
 */
declare function EnableDoorActionFlags(doorId: number | string, flags: number | string): void;
/**
 * Enables the entity-mask rendering effect.
 */
declare function EnableEntitymask(): void;
/**
 * Enables health recovery for the ped.
 * @param ped Current ped handle.
 */
declare function EnablePedHealthRecharge(ped: Ped): void;
/**
 * Switches aircraft stall warning sounds on or off for the vehicle.
 * @param vehicle Handle of the vehicle whose audio behavior is affected.
 * @param enabled True enables the named behavior. False disables it.
 */
declare function EnableStallWarningSounds(vehicle: Vehicle, enabled: boolean): void;
/**
 * Enables or disables weapon selection for a ped.
 * @param ped Character whose state or task is being inspected or changed.
 * @param enabled True enables the named setting and false clears it.
 */
declare function EnableWeaponSelection(ped: Ped, enabled: boolean): void;
/**
 * Ends the current blood decal trail.
 */
declare function EndBloodTrailDecals(): void;
/**
 * Releases the key iterator's resources.
 * @param handle Key search handle returned by StartFindKvp.
 */
declare function EndFindKvp(handle: number): void;
/**
 * Ends the active petrol decal trail.
 */
declare function EndPetrolTrailDecals(): void;
/**
 * Draws the text, for this frame.
 * @param x Across the screen, from 0 (left) to 1 (right).
 * @param y Down the screen, from 0 (top) to 1 (bottom).
 */
declare function EndTextCommandDisplayText(x: number, y: number): void;
/**
 * Gives the lines a text takes between the edges of SetTextWrap.
 * @param x Where the text would start.
 * @param y Read and ignored.
 * @returns The number of lines.
 */
declare function EndTextCommandGetNumberOfLinesForString(x: number, y: number): number;
/**
 * Gives the width of the text started by BeginTextCommandGetScreenWidthOfDisplayText.
 * @param p0 Read and ignored.
 * @returns The width, as a part of the screen.
 */
declare function EndTextCommandGetScreenWidthOfDisplayText(p0?: boolean): number;
/**
 * Tries to add an inventory component to the vehicle if needed. Reports whether it is present afterwards.
 * @param vehicleLive Valid loaded vehicle.
 * @returns Tries to add an inventory component to the vehicle if needed. Reports whether it is present afterwards.
 */
declare function EnsureVehicleInventory(vehicleLive: Vehicle): boolean;
/**
 * Clamps the weight to 0-1 and evaluates the selected curve. Curve 0 returns the clamped weight unchanged. The full set of permitted indices is not known yet.
 * @param curveIndex Selects an interpolation curve. The complete set of valid indices is unknown.
 * @param fraction Dimensionless interpolation weight. Values are clamped to 0-1.
 * @returns Single-precision number. Curve 0 returns the clamped weight unchanged.
 */
declare function EvaluateNormalizedEasingCurve(curveIndex: number, fraction: number): number;
/**
 * Clears all four event histories attached to the ped.
 * @param ped Ped whose reaction, profile or event history is used.
 */
declare function EventFlushAllEventTrackers(ped: Ped): void;
/**
 * Returns the entity recorded for this event, or zero if the reference is missing or expired. Use a defined type from 0 to 700, bank 0 or 1 and slot 0 to 3.
 * @param ped Ped whose reaction, profile or event history is used.
 * @param historyType Event index within the history bank.
 * @param historyBank Index of the event-history bank inside the tracker. Which values are valid is not known yet.
 * @param trackerSlot Tracker slot on the ped. The four slots are numbered 0 through 3.
 * @returns Source entity, or zero if the record or source is unavailable.
 */
declare function EventGetSourceEntityFromEvent(ped: Ped, historyType: number, historyBank: number, trackerSlot: number): Entity;
/**
 * Returns elapsed game time in milliseconds, or -1 without a valid timestamp. Use a defined type from 1 to 700, bank 0 or 1 and slot 0 to 3.
 * @param ped Ped whose reaction, profile or event history is used.
 * @param historyType Event index within the history bank.
 * @param historyBank Index of the event-history bank inside the tracker. Which values are valid is not known yet.
 * @param trackerSlot Tracker slot on the ped. The four slots are numbered 0 through 3.
 * @returns Elapsed clock units, or -1 if the timestamp is unavailable.
 */
declare function EventGetTimeSinceEvent(ped: Ped, historyType: number, historyBank: number, trackerSlot: number): number;
/**
 * Checks whether the channel has a message waiting.
 * @param channel Identifier of the interface message channel.
 * @returns True if a message is available.
 */
declare function EventsUiIsPending(channel: Hash): boolean;
/**
 * Copies the front message and leaves it in the queue.
 * @param channel Identifier of the interface message channel.
 * @returns found (boolean) - True if a message is available. ; messageOut (bytes[24]) - First 24-byte message, left in the queue.
 */
declare function EventsUiPeekMessage(channel: Hash): [boolean, string];
/**
 * Discards the front message from the channel.
 * @param channel Identifier of the interface message channel.
 */
declare function EventsUiPopMessage(channel: Hash): void;
/**
 * Runs a command line through the command dispatcher.
 * @param commandLine Command name followed by its arguments as a single string.
 */
declare function ExecuteCommand(commandLine: string): void;
/**
 * Requests a head destruction effect associated with the weapon identifier.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param weaponHash Name or hash of the weapon
 */
declare function ExplodePedHead(ped: Ped, weaponHash: Hash): void;
/**
 * Requests an explosion of the specified vehicle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param useDefaultAttribution When false, allows the supplied owner to be considered.
 * @param ownerEntity Entity supplied for attribution. The attribution rules are not confirmed yet.
 */
declare function ExplodeVehicle(vehicle: Vehicle, useDefaultAttribution: boolean | null, ownerEntity: Entity): void;
/**
 * Extends a behavior deadline if the new time is later.
 * @param ped Current ped handle.
 * @param bank Existing series number. Only the low byte is read.
 * @param delay Positive delay added to the current counter. Unit not confirmed yet.
 */
declare function ExtendPedEventDeadline(ped: Ped, bank: number, delay: number): void;
/**
 * Puts out the fire on an entity, like StopEntityFire with both options. On a ped, it kills it.
 * @param entity Valid world entity.
 */
declare function ExtinguishEntityFire(entity: Entity): void;
/**
 * Applies an injured locomotion override.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param enabled true enables the named behaviour or flag. false clears it. Seen in the game: true.
 * @param intensity Strength of the effect. Seen in the game: 1, 0.8, 0.4.
 */
declare function FakeSetPedLocoInjured(ped: Ped, enabled: boolean | null, intensity: number): void;
/**
 * Collects attached carryable entities in the supplied item set.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param itemSet Existing item-set identifier that receives the attached entities.
 */
declare function FindAllAttachedCarriableEntities(ped: Ped, itemSet: number): void;
/**
 * Returns the closest group entry key within the radius, or zero if no point qualifies.
 * @param position Search center.
 * @param radius Exclusive distance limit.
 * @param groupKey Group lookup key with a global fallback.
 * @returns Unsigned integer.
 */
declare function FindClosestEventGroupEntry(position: Place, radius: number, groupKey: number): number;
/**
 * Finds the nearest group entry within range matching the selected state. Returns its key or zero.
 * @param position Search center.
 * @param radius Exclusive distance limit.
 * @param groupKey Group lookup key.
 * @param requiredState Required state of the first entry flag.
 * @returns Unsigned integer.
 */
declare function FindClosestEventGroupEntryByFlag(position: Place, radius: number, groupKey: number, requiredState: boolean): number;
/**
 * Returns the closest group entry key within the radius after filtering masked attributes, or zero if none matches.
 * @param position Search center.
 * @param radius Exclusive distance limit.
 * @param groupKey Group lookup key, falling back to a global search if no group has it.
 * @param mask Mask of attributes to compare.
 * @param expected Value expected after masking.
 * @returns Unsigned integer.
 */
declare function FindClosestEventGroupEntryByMask(position: Place, radius: number, groupKey: number, mask: number, expected: number): number;
/**
 * Returns the entity associated with looting the ped, or 0 if unavailable.
 * @param ped Handle of the ped being inspected.
 * @returns The entity associated with looting the ped, or 0 if unavailable.
 */
declare function FindEntityLootingPed(ped: Ped): Entity;
/**
 * Reads the next matching resource key.
 * @param handle Key search handle returned by StartFindKvp.
 * @returns Key or nil when the iterator is exhausted.
 */
declare function FindKvp(handle: number): string | null;
/**
 * Finds a nearby scenario point of the requested type.
 * @param position World position in x, y, z order.
 * @param scenarioHash 32-bit identifier of a scenario type.
 * @param radius Radius of the relevant area in metres.
 * @param searchOption Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @returns Scenario-point reference.
 */
declare function FindScenarioOfTypeHash(position: Place, scenarioHash: Hash, radius: number, searchOption?: boolean, optionA?: boolean): Entity;
/**
 * Looks up the owner of a binding by its code.
 * @param bindingCode 32-bit integer. Which values are valid is not known yet.
 * @returns owner (integer) - Owner value, zero if absent. ; binding (integer) - Associated binding number or -1.
 */
declare function FindScriptBindingOwnerByCode(bindingCode: number): [number, number];
/**
 * Requests repair of the object's fragment.
 * @param object Handle of the world object. Fragment operations require a destructible object.
 */
declare function FixObjectFragment(object: Prop): void;
/**
 * Tests whether a story progression flag is present. Unknown flags return false.
 * @param flagHash Story flag name or hash. The keys "flowchapter1complete" and "flowchapter2complete" track chapter completion. Zero and unknown keys return false. Examples: 1677193963, 901846654, 1202731612, 0x98175B29.
 * @returns True if the flag is present, otherwise false.
 */
declare function FlowFlag(flagHash: Hash): boolean;
/**
 * Clears one of the ped's four tracker histories.
 * @param ped Ped whose reaction, profile or event history is used.
 * @param trackerSlot Tracker slot on the ped. The four slots are numbered 0 through 3.
 */
declare function FlushPedEventTrackerSlot(ped: Ped, trackerSlot: number): void;
/**
 * Clears the history in the fourth tracker slot.
 * @param ped Ped whose reaction, profile or event history is used.
 */
declare function FlushPedEventTrackerSlotThree(ped: Ped): void;
/**
 * Accepts a flush request. Stored writes already use the same persistence path.
 */
declare function FlushResourceKvp(): void;
/**
 * Requests removal of the persistent character's spawned world ped.
 * @param perschar Persistent-character record, obtained by looking up a character definition or converting a ped.
 */
declare function ForceDespawnPerschar(perschar: Perschar): void;
/**
 * Requests an immediate AI and animation update for the entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @param updateOption Selects the update path. Its effect on animation timing is not confirmed yet. Seen in the game: 1.
 */
declare function ForceEntityAiAndAnimationUpdate(entity: Entity, updateOption?: boolean): void;
/**
 * Forces the idle camera off, including one already running. Lift it with ReleaseIdleCamForce(true).
 * @param optionA Blocks the idle camera in both cases
 * @param optionB true seems to forget that the player has just acted. Give false.
 */
declare function ForceIdleCamOff(optionA?: boolean, optionB?: boolean): void;
/**
 * Requests immediate setup of leg inverse kinematics.
 * @param ped Ped being examined or modified. Use a live ped handle.
 */
declare function ForceInstantLegIkSetup(ped: Ped): void;
/**
 * Requests an immediate law response for the player. Returns a response identifier or -1 on failure.
 * @param playerPed Current player character, normally PlayerPedId().
 * @param lawKey Optional law response lookup key. Zero omits this lookup. Enumerated values are not confirmed yet.
 * @param responseKey Optional law response lookup key. Zero omits this lookup. Enumerated values are not confirmed yet.
 * @returns Response identifier, or -1 on failure.
 */
declare function ForceLawOnLocalPlayerImmediately(playerPed: Ped, lawKey: number, responseKey: number): number;
/**
 * Queues a lightning flash in the weather system.
 */
declare function ForceLightningFlash(): void;
/**
 * Makes a lightning bolt fall at a place.
 * @param position World-space location as x, y and z in metres.
 */
declare function ForceLightningFlashAtCoords(position: Place): void;
/**
 * Requests an AI and animation update for the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param updateOptionA Additional update a switch. What each state does is not known yet. Seen in the game: false.
 * @param updateOptionB Additional update b switch. What each state does is not known yet. Seen in the game: false.
 */
declare function ForcePedAiAndAnimationUpdate(ped: Ped, updateOptionA?: boolean, updateOptionB?: boolean): void;
/**
 * Requests the ped's death with a source ped and weapon identifier.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param killerPed Ped credited with the death.
 * @param weaponHash Name or hash of the weapon
 */
declare function ForcePedDeath(ped: Ped, killerPed: Ped, weaponHash?: Hash): void;
/**
 * Puts a ped in a movement state of the game: lying down, crawling, crouched.
 * @param ped Ped to act on. Use a live ped handle.
 * @param motionHash The state to take, by its name: MotionState_Prone_Idle lies down, MotionState_Prone_Walk crawls, MotionState_Crouch_Idle crouches
 * @param motionMode Movement transition mode selector. 0 works.
 * @param motionOption Additional motion switch. false works
 * @returns true, even when the game has no such state: the value proves nothing.
 */
declare function ForcePedMotionState(ped: Ped, motionHash: Hash, motionMode: number, motionOption?: boolean): boolean;
/**
 * Requests that the ped deploy a parachute.
 * @param ped Ped being examined or modified. Use a live ped handle.
 */
declare function ForcePedToOpenParachute(ped: Ped): void;
/**
 * Forces the entity's room assignment in the specified interior.
 * @param entity Live world entity whose state is queried or changed.
 * @param interior Identifier returned by an interior lookup.
 */
declare function ForceRoomForEntity(entity: Entity, interior: number): void;
/**
 * Requests the persistent character's world ped. The result can be empty while spawning.
 * @param perschar Persistent-character record, obtained by looking up a character definition or converting a ped.
 * @returns Handle of the world ped if already available, otherwise 0. The spawn request can still be pending.
 */
declare function ForceSpawnPerschar(perschar: Entity): Ped;
/**
 * Freezes the entity at its current position or releases it to move again.
 * @param entity Current handle of the world entity to inspect or change.
 * @param frozen True freezes the position. False releases the freeze. Seen in the game: 1, 0.
 */
declare function FreezeEntityPosition(entity: Entity, frozen: boolean): void;
/**
 * Requests a station freeze and blocks time offset changes while the station is frozen.
 * @param stationKey Hash of an existing radio station.
 */
declare function FreezeRadioStationByHash(stationKey: Hash): void;
/**
 * Returns the game timer in milliseconds.
 * @returns The game timer in milliseconds.
 */
declare function GET_GAME_TIMER(): number;
/**
 * Reads the ped's accuracy modifier against the local player.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns Ped's accuracy modifier against the local player.
 */
declare function GetAccuracyAgainstLocalPlayerModifier(ped: Ped): number;
/**
 * Lists the players you can see: yourself and those close enough to exist in your game.
 * @returns The player indexes: yours first (0), then the other players who are in your world.
 */
declare function GetActivePlayers(): number[];
/**
 * Returns the mission type code for the vehicle's current task.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @returns The mission type code for the vehicle's current task.
 */
declare function GetActiveVehicleMissionType(vehicle: Vehicle): number;
/**
 * Lists the peds: on the server, the players and the shared passers-by; on the client, those in your game.
 * @returns The peds.
 */
declare function GetAllPeds(): Ped[];
/**
 * Lists nonempty vehicle model names in catalogue order.
 * @returns Array of vehicle model names, indexed from 1.
 */
declare function GetAllVehicleModels(): string[];
/**
 * Lists the vehicles: on the server, those of all the players and of the shared traffic; on the client, those in your game.
 * @returns The vehicles.
 */
declare function GetAllVehicles(): Vehicle[];
/**
 * Reads the clip count for a specific inventory weapon.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @param guid Identifier of one weapon instance in this character's inventory. Pass the four words obtained for that instance.
 * @returns found (boolean) - True when the clip count was obtained. ; outRounds (integer) - Number of rounds in the clip.
 */
declare function GetAmmoInClipByInventoryUid(ped: Ped, guid: Uint8Array | string): [boolean, number];
/**
 * Reads the ammunition count associated with a weapon instance.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @param guid Identifier of one weapon instance in this character's inventory. Pass the four words obtained for that instance.
 * @returns Round count. Equipped and stowed instances can use different counters, including the reserve for a stowed weapon.
 */
declare function GetAmmoInPedWeaponFromGuid(ped: Ped, guid: Uint8Array | string): number;
/**
 * Looks up the ammunition type recommended by a weapon definition.
 * @param weaponHash Weapon definition name or hash, for example weaponspec_autorifle_special_default.
 * @returns Ammunition type hash, or 0 if none can be resolved.
 */
declare function GetAmmoRecommendedTypeForWeapon(weaponHash: Hash): number;
/**
 * Returns the angle between two planar vectors.
 * @param x1 X component of the first vector.
 * @param y1 Y component of the first vector.
 * @param x2 X component of the second vector.
 * @param y2 Y component of the second vector.
 * @returns The angle between two planar vectors.
 */
declare function GetAngleBetween2dVectors(x1: number, y1: number, x2: number, y2: number): number;
/**
 * Gives the length of an animation.
 * @param dict A loaded animation dictionary.
 * @param clip The name of the clip.
 * @returns Its length in seconds, or 0 when the dictionary is not loaded.
 */
declare function GetAnimDuration(dict: string, clip: string): number;
/**
 * Reads a Boolean tuning parameter on an animal. Returns false when the parameter or component is unavailable.
 * @param animal Existing animal ped with the relevant behaviour component.
 * @param boolTuning Boolean tuning index, 0-119. Index 57 occurs. The setting names are not confirmed yet.
 * @returns Current Boolean setting, or false when unavailable.
 */
declare function GetAnimalTuningBoolParam(animal: Ped, boolTuning: number): boolean;
/**
 * The lowest the ground can be at this place of the map, even where nothing is loaded.
 * @param worldX Horizontal world coordinate in distance units along the indicated axis.
 * @param worldY Horizontal world coordinate in distance units along the indicated axis.
 * @returns A height, in metres.
 */
declare function GetApproxFloorForPoint(worldX: number, worldY: number): number;
/**
 * The highest the ground can be at this place of the map, even where nothing is loaded.
 * @param worldX Horizontal world coordinate in distance units along the indicated axis.
 * @param worldY Horizontal world coordinate in distance units along the indicated axis.
 * @returns A height, in metres.
 */
declare function GetApproxHeightForPoint(worldX: number, worldY: number): number;
/**
 * Reads render width divided by render height.
 * @returns Dimensionless width-to-height ratio of the render surface.
 */
declare function GetAspectRatio(): number;
/**
 * Looks up an associated entity by code. Code 2 is used to select a vehicle.
 * @param entity World entity reference.
 * @param lookupCode Key used in the lookup.
 * @param option Switch that selects a processing path. What it means in the game is not known yet.
 * @returns The real type of this result is not known yet.
 */
declare function GetAssociatedEntityByCode(entity: Entity, lookupCode: number, option?: boolean): Entity;
/**
 * Reads the current attribute rank, including its modifier. Missing attributes return zero.
 * @param ped Character whose state or task is being inspected or changed.
 * @param attributeId Attribute index from 0 to 36. The ped must have a record for the selected attribute. Examples: 24, 33, 31, 30, 25, 27.
 * @returns Base rank plus its modifier, or zero for a missing record.
 */
declare function GetAttributeRank(ped: Ped, attributeId: number): number;
/**
 * Reads the code at the start of an award entry. Returns zero if the record or index is missing.
 * @param awardKey Award definition key.
 * @param index Zero-based item entry index. Negative values and indices greater than or equal to the count fail the lookup.
 * @param option Selects an option of the operation. Signed 32-bit input. Which values are valid is not known yet.
 * @returns Signed 32-bit result.
 */
declare function GetAwardEntryCodeAtIndex(awardKey: Hash, index: number, option?: number): number;
/**
 * Writes the inventory identifier of the selected sidearm.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @param ignoreEmptyAmmo True allows candidates with an empty ammunition reserve to pass the ammunition check. false applies the check for weapons using limited ammunition.
 * @param selectionMode Selects inventory search mode 1 when true and mode 2 when false. Its effect on the search order is not confirmed yet.
 * @returns outGuid (bytes[16]) - Instance ID as four 32-bit words.
 */
declare function GetBestPedShortarmGuid(ped: Ped, ignoreEmptyAmmo: boolean, selectionMode: boolean): string;
/**
 * Ranks eligible weapons in the character's inventory and returns the selected definition.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @param ignoreEmptyAmmo true allows candidates with an empty ammunition reserve to pass the ammunition check. false applies the check for weapons using limited ammunition.
 * @returns Selected weapon hash, or 0 when no weapon was selected.
 */
declare function GetBestPedWeapon(ped: Ped, ignoreEmptyAmmo: boolean): number;
/**
 * Selects an eligible weapon from a particular weapon group.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @param groupHash Weapon group to search. GetWeapontypeGroup supplies a group. GROUP_PISTOL (0x18D5FA97) identifies pistols.
 * @param ignoreEmptyAmmo true allows candidates with an empty ammunition reserve to pass the ammunition check. false applies the check for weapons using limited ammunition.
 * @returns Definition hash of the selected weapon, or 0 if no candidate is found.
 */
declare function GetBestPedWeaponInGroup(ped: Ped, groupHash: Hash, ignoreEmptyAmmo: boolean): number;
/**
 * Writes the inventory identifier of the highest-ranked eligible weapon.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @param ignoreEmptyAmmo True allows candidates with an empty ammunition reserve to pass the ammunition check. false applies the check for weapons using limited ammunition.
 * @param selectionMode Selects inventory search mode 1 when true and mode 2 when false. Its effect on the search order is not confirmed yet.
 * @returns outGuid (bytes[16]) - Instance ID as four 32-bit words.
 */
declare function GetBestPedWeaponInInventory(ped: Ped, ignoreEmptyAmmo: boolean, selectionMode: boolean): string;
/**
 * Returns the base-two logarithm of a positive number.
 * @param positiveValue Strictly positive real number.
 * @returns Returns the base-two logarithm of a positive number.
 */
declare function GetBinaryLogarithm(positiveValue: number): number;
/**
 * Says where a movie of the game is.
 * @param movie Number of the movie, from SetBinkMovie.
 * @returns 0: no movie. 1: loading. 2: ready, playing, or over.
 */
declare function GetBinkMovieState(movie: number): number;
/**
 * Says how far a movie of the game has played.
 * @param movie Number of the movie, from SetBinkMovie.
 * @returns The place, from 0.0, its beginning, to 100.0, its end, where it stays with its last image.
 */
declare function GetBinkMovieTime(movie: number): number;
/**
 * Returns the world position associated with the map marker.
 * @param blip Handle of a map marker, as returned when a marker is created.
 * @returns A three-component position in world coordinates.
 */
declare function GetBlipCoords(blip: number): Vector3;
/**
 * Looks up the map marker attached to an entity for a specified group. Zero means none was found.
 * @param entity Live world entity whose state is queried or changed.
 * @param groupHash Group key used to label or look up an entity's attached marker. Seen in the game: 0xEA2BE367.
 * @returns Marker handle for this entity and group. Zero means no marker was resolved.
 */
declare function GetBlipFromEntity(entity: Entity, groupHash: Hash): number;
/**
 * Tells whether ambient events are blocked for the ped, by the setting or by the task it runs.
 * @param ped Ped to inspect.
 * @returns True when blocking is enabled.
 */
declare function GetBlockingOfNonTemporaryEvents(ped: Ped): boolean;
/**
 * Returns 1, 2 or 3 by boat length. Returns 0 for unsupported model types.
 * @param modelId Full vehicle model identifier.
 * @returns Returns 1, 2 or 3 by boat length. Returns 0 for unsupported model types.
 */
declare function GetBoatModelLengthClass(modelId: Hash): number;
/**
 * Returns the script camera's world position.
 * @param cam Integer camera handle returned by CreateCamera.
 * @returns The script camera's world position.
 */
declare function GetCamCoord(cam: Cam): Vector3;
/**
 * Reads the camera far clipping distance or returns zero for a missing camera.
 * @param camera Script camera ID.
 * @returns Reads the camera far clipping distance or returns zero for a missing camera.
 */
declare function GetCamFarClip(camera: number): number;
/**
 * Reads the field of view of a scripted camera in degrees.
 * @param camera Live scripted camera handle obtained from camera creation.
 * @returns Camera field of view in degrees.
 */
declare function GetCamFov(camera: Cam): number;
/**
 * Returns the script camera's Euler angles in degrees.
 * @param cam Integer camera handle returned by CreateCamera.
 * @param rotationOrder Euler order index, 0-5. Use the same order for reading and writing. Order 2 is observed. The axis sequence per index is not confirmed yet. Default is 2.
 * @returns The script camera's Euler angles in degrees.
 */
declare function GetCamRot(cam: Cam, rotationOrder?: number): Vector3;
/**
 * Returns the state code of the carriable entity, including code 6 in observed comparisons.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns The state code of the carriable entity, including code 6 in observed comparisons.
 */
declare function GetCarriableEntityState(entity: Entity): number;
/**
 * Looks up the human character carrying the entity.
 * @param entity World entity used as the target or attachment reference.
 * @returns Handle of the human carrying the entity, or 0 if no human carrier resolves.
 */
declare function GetCarrierAsHuman(entity: Entity): Ped;
/**
 * Returns the ped carrying the specified entity.
 * @param entity World entity used as the target or attachment reference.
 * @returns Handle of the carrying ped, or 0 when no carrier resolves.
 */
declare function GetCarrierAsPed(entity: Entity): Ped;
/**
 * Returns the centre-of-gravity offset from the entity's physics data.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns The centre-of-gravity offset from the entity's physics data.
 */
declare function GetCgOffset(entity: Entity): Vector3;
/**
 * Gives the place of a character in an inventory: what they own is under it.
 * @param inventoryId ID of the inventory to use.
 * @returns guidOut (bytes[16]) - Instance ID as four 32-bit words.
 */
declare function GetCharacterInventoryItemGuid(inventoryId: number): string;
/**
 * Looks up the text label key for a character name.
 * @param characterKey Character key in the name registry.
 * @returns Unsigned 32-bit result.
 */
declare function GetCharacterNameLabelHash(characterKey: number): number;
/**
 * Builds managed text for the name associated with the entity.
 * @param entity Entity to resolve.
 * @param option Name lookup mode, precise effect unknown.
 * @returns 64-bit result. Its meaning is not confirmed yet.
 */
declare function GetCharacterNameText(entity: Entity, option?: boolean): number | string;
/**
 * Returns the protagonist's integer statistic, or 0 if unavailable.
 * @param characterHash Persistent story identity name or hash, such as "jason" or "lucia".
 * @param statIndex Protagonist statistic index. 14 selects weight and 29 muscle, both expressed as percentages.
 * @returns The protagonist's integer statistic, or 0 if unavailable.
 */
declare function GetCharacterStatInt(characterHash: Hash, statIndex: number): number;
/**
 * Returns the day of the month on the game calendar.
 * @returns The day of the month on the game calendar.
 */
declare function GetClockDayOfMonth(): number;
/**
 * Returns the weekday index on the game calendar.
 * @returns The weekday index on the game calendar.
 */
declare function GetClockDayOfWeek(): number;
/**
 * Returns the hour on the game clock, from 0 to 23.
 * @returns The hour on the game clock, from 0 to 23.
 */
declare function GetClockHours(): number;
/**
 * Returns the minute on the game clock, from 0 to 59.
 * @returns The minute on the game clock, from 0 to 59.
 */
declare function GetClockMinutes(): number;
/**
 * Reads the month from the in-game calendar.
 * @returns Month index from 0 (January) through 11 (December). Add 1 for display.
 */
declare function GetClockMonth(): number;
/**
 * Returns the second on the game clock, from 0 to 59.
 * @returns The second on the game clock, from 0 to 59.
 */
declare function GetClockSeconds(): number;
/**
 * Maps a day phase through a piecewise time curve and writes hours, minutes and seconds as separate integers.
 * @param dayPhase Fraction of the day to convert using the time curve.
 * @returns hoursOut (integer) - Hour component. ; minutesOut (integer) - Minute component. ; secondsOut (integer) - Second component.
 */
declare function GetClockTimeFromDayPhase(dayPhase: number): [number, number, number];
/**
 * Returns the year on the game calendar.
 * @returns The year on the game calendar.
 */
declare function GetClockYear(): number;
/**
 * Finds the position of the closest active fire to the supplied point.
 * @param firePosition Initial vector. Set it to zero.
 * @param position World coordinates in metres, in x, y, z order.
 * @returns found (boolean) - True when the nearest position was written. On failure the destination is left untouched. ; firePosition (vector3) - Position of the nearest fire.
 */
declare function GetClosestFirePos(firePosition: Place, position: Place): [boolean, Vector3];
/**
 * Finds the nearest object of a model that a script or the game created. Most of those the map placed are not seen.
 * @param position The centre, in the world.
 * @param radius How far around it, in metres.
 * @param modelId Model name, or its hash (GetHashKey).
 * @param scriptCheck Leave it at false.
 * @returns The nearest object of this model, or 0.
 */
declare function GetClosestObjectOfType(position: Place, radius: number, modelId: Hash, scriptCheck: boolean): Prop;
/**
 * Searches for the closest matching ped and writes its reference.
 * @param position World coordinates of the point, in metres.
 * @param radius Radius measured from the supplied centre, in metres.
 * @param searchOptionA Additional search a switch. What each state does is not known yet.
 * @param searchOptionB Additional search b switch. What each state does is not known yet.
 * @param searchOptionC Additional search c switch. What each state does is not known yet.
 * @param searchOptionD Additional search d switch. What each state does is not known yet.
 * @param searchOptionE Additional search e switch. What each state does is not known yet.
 * @param searchOptionF Additional search f switch. What each state does is not known yet.
 * @returns found (boolean) - True if the lookup succeeds. Read the separate output only for a successful lookup. ; outPed (Ped) - Nearest matching ped or zero.
 */
declare function GetClosestPed(position: Place, radius: number, searchOptionA?: boolean, searchOptionB?: boolean, searchOptionC?: boolean, searchOptionD?: boolean, searchOptionE?: boolean, searchOptionF?: boolean): [boolean, Ped];
/**
 * Projects a point onto a line. The switch limits the projection to the segment between the two endpoints.
 * @param point World-space location as x, y and z in metres.
 * @param lineStart Starting point in world coordinates.
 * @param lineEnd Endpoint in world coordinates.
 * @param clampToSegment True clamps to either endpoint outside the segment. False permits projection beyond the endpoints. Seen in the game: true.
 * @returns A three-component position in world coordinates.
 */
declare function GetClosestPointOnLine(point: Place, lineStart: Place, lineEnd: Place, clampToSegment: boolean): Vector3;
/**
 * Returns a point on the shape used to measure distance to the volume. Returns a zero vector on failure.
 * @param volumeId Volume whose shape is queried.
 * @param position Position used to measure distance.
 * @returns A 16-byte result. The current binding has no established result marker for this layout.
 */
declare function GetClosestPointOnVolume(volumeId: number, position: Place): Vector3;
/**
 * Finds a nearby road segment and provides its endpoints, lane counts and width.
 * @param position World-space location as x, y and z in metres.
 * @param minLength Unused slot. Keep the suggested value.
 * @param minLanes Unused slot. Keep the suggested value.
 * @returns found (boolean) - True for a successful query. Consume the output fields only on success. ; firstNode (vector3) - First endpoint of the road segment. ; secondNode (vector3) - Second endpoint of the road segment. ; forwardLanes (integer) - Lane count in one direction. ; backwardLanes (integer) - Lane count in the opposite direction. ; width (number) - Road segment width.
 */
declare function GetClosestRoad(position: Place, minLength?: number, minLanes?: number): [boolean, Vector3, Vector3, number, number, number];
/**
 * Finds a vehicle near a world position using the model and search filters.
 * @param position World position in x, y, z order.
 * @param radius Radius of the relevant area in metres.
 * @param modelId Model name, or its hash (GetHashKey).
 * @param searchFlags Option bits for this operation. The effect of each bit is not confirmed yet.
 * @returns The vehicle found by the search, or an empty reference.
 */
declare function GetClosestVehicle(position: Place, radius: number, modelId: Hash, searchFlags: number): Vehicle;
/**
 * Returns the nearest eligible vehicle area index by horizontal distance, or -1 if none qualifies.
 * @param position World position.
 * @param radius Positive area radius.
 * @param areaRestrict True requires an extra property on the selected area.
 * @returns Returns the nearest eligible vehicle area index by horizontal distance, or -1 if none qualifies.
 */
declare function GetClosestVehicleAreaIndex(position: Place, radius: number, areaRestrict: boolean): number;
/**
 * Finds the closest vehicle by its front point while excluding one vehicle.
 * @param position The point to search from.
 * @param radius The search radius in metres.
 * @param modelId 0 for every model.
 * @param searchFlags Pass 70.
 * @param exclude A vehicle to leave out, or 0.
 * @returns Finds the closest vehicle by its front point while excluding one vehicle.
 */
declare function GetClosestVehicleByFrontPoint(position: Place, radius: number, modelId: number | string, searchFlags: number, exclude: Entity): Entity;
/**
 * Finds the closest vehicle by its rear point while excluding one vehicle.
 * @param position The point to search from.
 * @param radius The search radius in metres.
 * @param modelId 0 for every model.
 * @param searchFlags Pass 70.
 * @param exclude A vehicle to leave out, or 0.
 * @returns Finds the closest vehicle by its rear point while excluding one vehicle.
 */
declare function GetClosestVehicleByRearPoint(position: Place, radius: number, modelId: number | string, searchFlags: number, exclude: Entity): Entity;
/**
 * Finds the nearest eligible vehicle origin within the given radius.
 * @param position World point to check.
 * @param radius Positive search radius.
 * @param modelId 64-bit model ID, zero for no filter.
 * @param searchFlags Vehicle search flags.
 * @returns Finds the nearest eligible vehicle origin within the given radius.
 */
declare function GetClosestVehicleInSphere(position: Place, radius: number, modelId: number | string, searchFlags: number): Entity;
/**
 * Finds a nearby vehicle node and writes its position and heading on success.
 * @param position World-space location as x, y and z in metres.
 * @param nodeFlags Bit mask selecting navigation options. The complete bit assignments are not confirmed yet.
 * @returns found (boolean) - True for a successful query. Consume the output fields only on success. ; positionOut (vector3) - Resulting world position. ; headingOut (number) - Heading at the selected point.
 */
declare function GetClosestVehicleNodeWithHeading(position: Place, nodeFlags?: number): [boolean, Vector3, number];
/**
 * Lists the places of the body where the game puts a piece (clothes, haircut, colour, makeup, tattoo), under its own names.
 * @returns The names of the slots, indexed from 1: hair, hairColor, beard, makeupLipstick, tattooArmUprLt, hats, tShirts, shoes...
 */
declare function GetClothesSlots(): string[];
/**
 * Reads a sixteen-byte property of a collectable item.
 * @param itemKey Collectable item key.
 * @param propertyKey Property key to look up.
 * @returns found (boolean) - True when the game found it. ; value (bytes[16]) - The property.
 */
declare function GetCollectableBlockProperty(itemKey: Hash, propertyKey: Hash): [boolean, string];
/**
 * Reads a true or false property of a collectable item.
 * @param itemKey Collectable item key.
 * @param property Property key to look up.
 * @returns found (boolean) - True when the game found it. ; value (boolean) - The property.
 */
declare function GetCollectableBoolProperty(itemKey: Hash, property: Hash): [boolean, boolean];
/**
 * Reads a true or false property of a collectable, by category and subcategory.
 * @param category Collectable category.
 * @param subcategory Collectable subcategory.
 * @param property Property key to look up.
 * @returns found (boolean) - True when the game found it. ; value (boolean) - The property.
 */
declare function GetCollectableCategoryBoolProperty(category: Hash, subcategory: Hash, property: Hash): [boolean, boolean];
/**
 * Reads a number of a collectable, by category and subcategory.
 * @param category Collectable category.
 * @param subcategory Collectable subcategory.
 * @param property Property key to look up.
 * @returns found (boolean) - True when the game found it. ; value (number) - The property.
 */
declare function GetCollectableCategoryFloatProperty(category: Hash, subcategory: Hash, property: Hash): [boolean, number];
/**
 * Reads a whole number of a collectable, by category and subcategory.
 * @param category Collectable category.
 * @param subcategory Collectable subcategory.
 * @param property Property key.
 * @returns found (boolean) - True when the game found it. ; value (integer) - The property.
 */
declare function GetCollectableCategoryIntProperty(category: number, subcategory: number, property: number): [boolean, number];
/**
 * Reads an indexed property of a collectable record.
 * @param key Lookup key for the selected registry. Its accepted keys are not known yet.
 * @param group 32-bit integer. Which values are valid is not known yet.
 * @param selector Selects a variant or field for this operation.
 * @param index Index into the selected sequence. The upper bound depends on the sequence.
 * @returns found (boolean) - True when the game found it. ; value (uint32) - The property.
 */
declare function GetCollectableCategoryPropertyAtIndex(key: number, group: number, selector: number, index: number): [boolean, number];
/**
 * Reads a number of a collectable item.
 * @param itemKey Collectable item key.
 * @param property Property key to look up.
 * @returns found (boolean) - True when the game found it. ; value (number) - The property.
 */
declare function GetCollectableFloatProperty(itemKey: Hash, property: Hash): [boolean, number];
/**
 * Reads a whole number of a collectable item.
 * @param itemCode Collectable key.
 * @param property Property key.
 * @returns found (boolean) - True when the game found it. ; value (integer) - The property.
 */
declare function GetCollectableIntProperty(itemCode: number, property: number): [boolean, number];
/**
 * Returns the model ID associated with a collectable definition.
 * @param recordId Identifier of the record to resolve.
 * @returns int64 value.
 */
declare function GetCollectableModel(recordId: number): number | string;
/**
 * Returns the collision intensity reported for this entity, or zero if unavailable.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns The collision intensity reported for this entity, or zero if unavailable.
 */
declare function GetCollisionIntensity(entity: Entity): number;
/**
 * Appears to return the last contact normal on the entity's side, or a zero vector if no contact is available.
 * @param entity Live entity handle.
 * @returns Appears to return the last contact normal on the entity's side, or a zero vector if no contact is available.
 */
declare function GetCollisionNormalOfLastHitForEntity(entity: Entity): Vector3;
/**
 * Gets the red, green, blue and alpha components of a named color, each from 0 to 255.
 * @param colorHash The colour, by its name or its hash: interface-colours.md has the 322 of them, for example "color_wanted", the red of the wanted level.
 * @returns red (integer) - Red from 0 to 255. ; green (integer) - Green from 0 to 255. ; blue (integer) - Blue from 0 to 255. ; alphaByte (integer) - Opacity from 0 to 255.
 */
declare function GetColorFromName(colorHash: Hash): [number, number, number, number];
/**
 * Reads one floating-point combat parameter.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param combatIndex What to read, by its number: numbers.md says what 55 of them are.
 * @returns One floating-point combat parameter.
 */
declare function GetCombatFloat(ped: Ped, combatIndex: number): number;
/**
 * Builds a discovered character name identifier. Failure returns zero.
 * @param nameSource 64-bit model ID used to look up the name.
 * @param modelSelector Selector for the model component of the name. Its meaning is provisional.
 * @param outfitSelector Selector for the outfit component of the name. Its meaning is provisional.
 * @returns Constructed name identifier, or 0 on failure.
 */
declare function GetConstructedDiscoveredCharacterName(nameSource: number | string, modelSelector: number | null, outfitSelector: number): number;
/**
 * Measures elapsed time since the input group's recorded activity.
 * @param controlGroup Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route. Seen in the game: 0, 1.
 * @returns Elapsed time in milliseconds since the group's last recorded input activity.
 */
declare function GetControlHowLongAgo(controlGroup: number): number;
/**
 * Returns how far a stick, a trigger or the mouse is pushed.
 * @param controlGroup Group of the controls
 * @param controlHash Name of the control, for example input_look_lr, or its key.
 * @returns From -1.0 to 1.0, 0.0 at rest.
 */
declare function GetControlNormal(controlGroup: number, controlHash: Hash): number;
/**
 * Returns two control option bytes packed into an unsigned 16-bit value, or zero when no record is found.
 * @param controlHash Control key used to look up the option pair.
 * @returns An unsigned 16-bit word (0-65535). Returns 0 when the identifier is missing.
 */
declare function GetControlRequestOptions(controlHash: Hash): number;
/**
 * Samples the action value before the normalized reader clamps it.
 * @param controlGroup Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route. Seen in the game: 2.
 * @param controlHash Input action name or its 32-bit hash, for example input_look_lr for the horizontal look axis. Seen in the game: 0xA987235F (input_look_lr), 0xD2047988 (input_look_ud).
 * @returns Unitless action value before clamping. No fixed output interval has been established.
 */
declare function GetControlUnboundNormal(controlGroup: number, controlHash: Hash): number;
/**
 * Converts the normalized action to an unsigned input value.
 * @param controlGroup Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route.
 * @param controlHash Input action name or its 32-bit hash, for example input_look_lr for the horizontal look axis.
 * @returns Integer strength. For normalized input -1, 0 and 1, the results are 0, 127 and 254 respectively.
 */
declare function GetControlValue(controlGroup: number, controlHash: Hash): number;
/**
 * Reads a configuration variable as text.
 * @param convarName Configuration variable name.
 * @param defaultValue Value returned when the setting is missing or cannot be converted.
 * @returns Stored text, or the supplied fallback (nil if omitted).
 */
declare function GetConvar(convarName: string, defaultValue?: string): string | null;
/**
 * Reads a Boolean configuration value. It recognizes true/false, 1/0, yes/no and on/off without regard to case.
 * @param convarName Configuration variable name.
 * @param defaultValue Value returned when the setting is missing or cannot be converted. Default is false.
 * @returns Converted boolean or the fallback.
 */
declare function GetConvarBool(convarName: string, defaultValue?: boolean): boolean;
/**
 * Reads a configuration variable as a floating-point number.
 * @param convarName Configuration variable name.
 * @param defaultValue Value returned when the setting is missing or cannot be converted. Default is 0.
 * @returns Converted number or the fallback.
 */
declare function GetConvarFloat(convarName: string, defaultValue?: number): number;
/**
 * Reads a configuration variable as an integer. Decimal values are truncated and true or false become 1 or 0.
 * @param convarName Configuration variable name.
 * @param defaultValue Value returned when the setting is missing or cannot be converted. Default is 0.
 * @returns Converted integer or the fallback.
 */
declare function GetConvarInt(convarName: string, defaultValue?: number): number;
/**
 * Searches for a nearby projectile of a specified type and writes its position when found.
 * @param ped Ped whose speech, audio or path state is used. Supply a live ped handle.
 * @param projectileHash 32-bit key selecting the simulated projectile or weapon type.
 * @param radius Search or effect radius in metres, measured from the center.
 * @param filterA Independent filtering switch at this position. Its selection rule is not confirmed yet.
 * @param filterB Independent filtering switch at this position. Its selection rule is not confirmed yet.
 * @returns found (boolean) - True for a successful query. Consume the output fields only on success. ; positionOut (vector3) - Resulting world position.
 */
declare function GetCoordsOfProjectileTypeWithinDistance(ped: Ped, projectileHash: Hash, radius: number, filterA: boolean, filterB: boolean): [boolean, Vector3];
/**
 * Looks up the dispatch type of the player's incident. Possible fallback values include 0 and 0x51B1978E.
 * @param playerPed Current player character, normally PlayerPedId().
 * @param incidentKey Law incident lookup key for this player. Zero selects the current entry.
 * @param includeFiltered True also accepts an incident normally excluded by the status filter. False applies the filter.
 * @returns 32-bit dispatch type key. Zero can mean no matching response.
 */
declare function GetCrimeDispatchTypeForPlayer(playerPed: Ped, incidentKey: number, includeFiltered: boolean): number;
/**
 * Writes the source weather, destination weather and current transition weight.
 * @returns fromWeather (Hash) - Starting weather hash. ; toWeather (Hash) - Target weather hash. ; blend (number) - Transition progress.
 */
declare function GetCurrWeatherState(): [number, number, number];
/**
 * Reads the ammunition type selected for one inventory weapon instance.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @param guid Identifier of one weapon instance in this character's inventory. Pass the four words obtained for that instance.
 * @returns Selected ammunition type hash, or 0 if the lookup fails.
 */
declare function GetCurrentAmmoTypeFromGuid(ped: Ped, guid: Uint8Array | string): number;
/**
 * Reads the defense multiplier against players, defaulting to one.
 * @param ped Current ped handle.
 * @returns Reads the defense multiplier against players, defaulting to one.
 */
declare function GetCurrentDefenseAgainstPlayersModifier(ped: Ped): number;
/**
 * Reads the current language identifier. If neither language setting is available, returns 0x08659ED8.
 * @returns Unsigned language identifier. 0x08659ED8 is the fallback.
 */
declare function GetCurrentLanguage(): number;
/**
 * Counts the local photos known to the photo system.
 * @returns Number of photos in the local collection.
 */
declare function GetCurrentNumberOfLocalPhotos(): number;
/**
 * Looks up the vehicle weapon selected for the character's seat.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @returns found (boolean) - True when a vehicle weapon hash was written. ; outWeapon (Hash) - Selected weapon hash.
 */
declare function GetCurrentPedVehicleWeapon(ped: Ped): [boolean, number];
/**
 * Reads the weapon definition from a character's equipment slot.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @param handSlot Weapon slot. Use 0 for the primary slot. Both 0 and 1 are in use. Other mapped indices in the first 18 slots are 2, 3, 9 and 10.
 * @param alternate False reads the primary record at this slot. true selects its alternate record.
 * @returns found (boolean) - Slot lookup result. In alternate mode it can be false even when the output hash was written. ; outWeapon (Hash) - Selected weapon hash.
 */
declare function GetCurrentPedWeapon(ped: Ped, handSlot: number, alternate: boolean): [boolean, number];
/**
 * Looks up the ammunition type of a world weapon object in the character's equipment context.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @param weaponObject World object representing this weapon. Obtain it from the character's equipped slot.
 * @returns Ammunition type hash, or 0 when a reference, or its configuration, is not available.
 */
declare function GetCurrentPedWeaponAmmoType(ped: Ped, weaponObject: Entity): number;
/**
 * Finds the world object for the weapon in an equipped slot.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @param handSlot Weapon slot. Use 0 for the primary slot. Both 0 and 1 are in use. Other mapped indices in the first 18 slots are 2, 3, 9 and 10.
 * @returns Weapon object handle, or 0 when no object is available.
 */
declare function GetCurrentPedWeaponEntityIndex(ped: Ped, handSlot: number): Entity;
/**
 * Returns the identity hash of the current story protagonist.
 * @returns The identity hash of the current story protagonist.
 */
declare function GetCurrentPlayerId(): number;
/**
 * Returns the track genre hash, falling back to the station genre. Returns the unspecified genre without a controller and zero if the record is missing.
 * @returns Returns the track genre hash, falling back to the station genre. Returns the unspecified genre without a controller and zero if the record is missing.
 */
declare function GetCurrentRadioGenreHash(): number;
/**
 * Returns the name of the resource running the script.
 * @returns Current resource name.
 */
declare function GetCurrentResourceName(): string;
/**
 * Returns the line a conversation has reached.
 * @param conversation The conversation, by its number in the game data.
 * @returns Number of the line being said, from 0; -1 when there is none.
 */
declare function GetCurrentScriptedConversationLine(conversation: Hash): number;
/**
 * Returns the current target entity of the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns Handle of the current combat target, or 0 if the ped has no target.
 */
declare function GetCurrentTargetForPed(ped: Ped): Entity;
/**
 * Returns the day of the month, 1 through 31, from a nonnegative timestamp in seconds since 1 January 1970.
 * @param timestamp Whole seconds since 1 January 1970. Calendar component queries are established for nonnegative values.
 * @returns Signed 32-bit integer. Returns the day of the month, 1 through 31, from a nonnegative timestamp in seconds since 1 January 1970.
 */
declare function GetDayOfMonthFromTimestamp(timestamp: number): number;
/**
 * Converts an hour, minute and second to a fraction of the day, then maps that fraction onto the game's day-phase curve. Valid components are 0-23, 0-59 and 0-59 respectively.
 * @param hours Hour of the day, 0 through 23.
 * @param minutes Minute within the hour, 0 through 59.
 * @param seconds Second within the minute, 0 through 59.
 * @returns Single-precision number.
 */
declare function GetDayPhaseForTime(hours: number, minutes: number, seconds: number): number;
/**
 * Returns the later of two day-phase boundaries in decimal game-clock hours. The pair is used to test whether the current time lies inside the daytime interval.
 * @returns Time of the later boundary in decimal hours.
 */
declare function GetDaytimeEndHour(): number;
/**
 * Returns the earlier of two day-phase boundaries in decimal game-clock hours. The pair is used to test whether the current time lies inside the daytime interval.
 * @returns Time of the earlier boundary in decimal hours.
 */
declare function GetDaytimeStartHour(): number;
/**
 * Counts decals of the selected type that roughly overlap the sphere. Decal size extends the test range.
 * @param decalType Nonzero hash of the decal type to find.
 * @param position World position.
 * @param radius Positive area radius.
 * @returns Counts decals of the selected type that roughly overlap the sphere. Decal size extends the test range.
 */
declare function GetDecalCountInRange(decalType: Hash, position: Place, radius: number): number;
/**
 * Finds the first slot the item fits and the parent provides.
 * @param itemHash Item definition key. Use the registered name or its 32-bit hash.
 * @param parentItemHash Catalogue key of the receiving parent item. Its category provides the candidate slots. Seen in the game: 0xD74179C5.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns The matching slot key. A failed match returns the key for slotid_none (0xA1212100).
 */
declare function GetDefaultItemSlotInfo(itemHash: Hash, parentItemHash: Hash, reserved?: number): number;
/**
 * Gives the bare hands of a ped, a weapon like the others for the game.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @returns The hash of weaponspec_unarmed_default, 0x5595784F, or 0 while the ped is knocked out.
 */
declare function GetDefaultUnarmedWeaponHash(ped: Ped): number;
/**
 * Like GetControlNormal, even when the control is disabled.
 * @param group The control group: 0 for the player, 2 for the menus.
 * @param control The control, by its name.
 * @returns How far the stick, the trigger or the mouse is pushed.
 */
declare function GetDisabledControlNormal(group: number, control: Hash): number;
/**
 * Like GetControlUnboundNormal, even when the control is disabled.
 * @param group The control group: 0 for the player, 2 for the menus.
 * @param control The control, by its name.
 * @returns How far the stick, the trigger or the mouse is pushed.
 */
declare function GetDisabledControlUnboundNormal(group: number, control: Hash): number;
/**
 * Returns the name the player can discover for an entity, and its type.
 * @param entity World entity used as the target or attachment reference.
 * @returns nameHash (Hash) - The name, or 0. ; nameType (integer) - Its type; 4 when there is none.
 */
declare function GetDiscoverableNameHashAndTypeForEntity(entity: Entity): [number, number];
/**
 * Returns the name discovery key associated with the model, or zero if lookup fails.
 * @param modelId Identifier accepted by the model registry.
 * @returns Signed 32-bit integer.
 */
declare function GetDiscoverableNameHashFromModel(modelId: Hash): number;
/**
 * Returns the door entity if it exists in the world, otherwise a null reference.
 * @param doorHash Key of the door to look up.
 * @returns Associated world entity reference, or a null reference.
 */
declare function GetDoorEntityFromHash(doorHash: Hash): Entity;
/**
 * Resolves a door key to the ID used to check its state.
 * @param doorHash The door: doors.md has the 3,570 of the map, each with its number here, what it opens and its place.
 * @returns 64-bit property, or zero if the door record is absent.
 */
declare function GetDoorIdFromHash(doorHash: Hash): number | string;
/**
 * Returns the ped in the driver's seat, or 0 when there is no driver.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @returns The ped in the driver's seat, or 0 when there is no driver.
 */
declare function GetDriverOfVehicle(vehicle: Vehicle): Ped;
/**
 * Adds matching members of a prop set to an item set.
 * @param propSet Reference of the instantiated prop set.
 * @param itemSet Destination item-set handle created by the caller. The query appends matches.
 * @param modelId Model name, or its hash (GetHashKey).
 * @param filterOptionA Selects a separate member-enumeration path. A model ID of zero omits the model filter.
 * @param filterOptionB Enables a temporary query mode only if filterOptionA is false. Its effect on membership is not confirmed yet.
 * @returns Number of matching members reported by the query.
 */
declare function GetEntitiesFromPropSet(propSet: Entity, itemSet: number, modelId: Hash, filterOptionA?: boolean, filterOptionB?: boolean): number;
/**
 * Adds matching entities inside a volume to the destination item set.
 * @param volume Handle of the search volume, created before the query.
 * @param itemSet Destination item-set handle created by the caller. The query appends matches.
 * @param entityClass Entity class filter. 1 selects peds and 2 vehicles. Code 3 selects a third class, probably objects, used in model-based lookups. Seen in the game: 2, 3, 1.
 * @returns Number of matches added to the item set.
 */
declare function GetEntitiesInVolume(volume: number, itemSet: number, entityClass: number): number;
/**
 * Finds the peds, the vehicles or the objects around a place, and puts them in a set.
 * @param position The centre, in the world.
 * @param radius How far around it, in metres.
 * @param itemSet The set that receives what is found, from CreateItemSet.
 * @param entityClass What to look for: 1 the peds, 2 the vehicles, 3 the objects.
 * @returns How many were found, 256 at most.
 */
declare function GetEntitiesNearPoint(position: Place, radius: number, itemSet: number, entityClass: number): number;
/**
 * Returns the entity's opacity value.
 * @param entity World entity to inspect or modify.
 * @returns The opacity, from 0 to 255 (opaque).
 */
declare function GetEntityAlpha(entity: Entity): number;
/**
 * Tells how far an animation has got.
 * @param entity Current handle of the world entity to inspect or change.
 * @param animDict 32-bit identifier of the animation dictionary or its clip, respectively. Use a matching pair.
 * @param clip 32-bit identifier of the animation dictionary or its clip, respectively. Use a matching pair.
 * @returns The progress of the animation, from 0 to 1; 0 when it is not playing.
 */
declare function GetEntityAnimCurrentTime(entity: Entity, animDict: Hash, clip: Hash): number;
/**
 * Returns the attachment parent, or 0 if there is no resolved parent.
 * @param child Handle of the entity mounted on the parent.
 * @returns The attachment parent, or 0 if there is no resolved parent.
 */
declare function GetEntityAttachedTo(child: Entity): Entity;
/**
 * Returns the bone index in the queried skeleton, or -1 for a zero or unknown key.
 * @param entity Live entity handle.
 * @param boneKey Nonzero key of the bone to look up in the skeleton.
 * @returns Returns the bone index in the queried skeleton, or -1 for a zero or unknown key.
 */
declare function GetEntityBoneIndexByHash(entity: Entity, boneKey: Hash): number;
/**
 * Finds a bone of an entity by its name.
 * @param entity The entity.
 * @param bone Name of the bone, or its hash: bones.md has those of a person, a car and a pistol, for example "PH_R_Hand", the right hand, made to hold something.
 * @returns Index of the bone, -1 when the entity does not have it.
 */
declare function GetEntityBoneIndexByName(entity: Entity, bone: Hash): number;
/**
 * Returns the three bone angles in model space in the selected rotation order. An alternate pose can be requested.
 * @param entity Live entity handle.
 * @param boneIndex Valid index in this entity's skeleton.
 * @param alternatePose Requests another pose if available. Use false for the usual pose.
 * @param rotationOrder Rotation order from 0 through 5.
 * @returns Returns the three bone angles in model space in the selected rotation order. An alternate pose can be requested.
 */
declare function GetEntityBoneLocalRotation(entity: Entity, boneIndex: number, alternatePose: boolean, rotationOrder: number): Vector3;
/**
 * Returns the apparent bone offset in entity space. An invalid index gives a zero vector.
 * @param entity World entity reference.
 * @param boneIndex Zero-based index into the skeleton. It must be below the bone count.
 * @returns The real type of this result is not known yet.
 */
declare function GetEntityBoneOffset(entity: Entity, boneIndex: number): Vector3;
/**
 * Checks whether the entity can take damage.
 * @param entity World entity to inspect or modify.
 * @returns true if the entity can take damage, otherwise false.
 */
declare function GetEntityCanBeDamaged(entity: Entity): boolean;
/**
 * Tests whether all selected carrying flags are set on the entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @param carryMask Bitmask of carrying flags. Bits 0 through 60 participate. Meanings of individual bits are not confirmed yet. Seen in the game: 8.
 * @returns True if all selected carrying flags are set on the entity.
 */
declare function GetEntityCarryingFlag(entity: Entity, carryMask: number | string): boolean;
/**
 * Returns an entity that touches this one.
 * @param entity Dynamic entity whose contacts are scanned.
 * @returns found (boolean) - True when the game found it. ; contact (Entity) - The entity it touches. ; detail (int64) - A value whose meaning is not confirmed yet.
 */
declare function GetEntityCollisionContact(entity: Entity): [boolean, Entity, number | string];
/**
 * Tests whether collision is disabled for the entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if collision is disabled for the entity.
 */
declare function GetEntityCollisionDisabled(entity: Entity): boolean;
/**
 * Reads an entity's world position, optionally resolving an associated object.
 * @param entity World entity to inspect or modify.
 * @param useEntity true reads the requested entity, false can select an associated object. Default is true.
 * @returns World coordinates in x, y, z order. A reference that does not exist gives a zero vector.
 */
declare function GetEntityCoords(entity: Entity, useEntity?: boolean): Vector3;
/**
 * Adds up damage still recorded on the victim for the given source. Returns zero if there is no match.
 * @param victim Entity whose damage history is checked.
 * @param source Entity to look up as the damage source.
 * @returns Adds up damage still recorded on the victim for the given source. Returns zero if there is no match.
 */
declare function GetEntityDamageFromEntity(victim: Entity, source: Entity): number;
/**
 * Builds a result from entries attached to the entity that match a type and optional key. Zero selects the unkeyed path.
 * @param entity World entity to resolve.
 * @param typeCode Identifies the requested record type. Signed 32-bit input. Which values are valid is not known yet.
 * @param filterKey Key that filters the selected records. Unsigned integer input. Which values are valid is not known yet.
 * @returns 64-bit result.
 */
declare function GetEntityEntriesByTypeAndKey(entity: Entity, typeCode: number, filterKey: number): number | string;
/**
 * Returns the entity's forward axis in world coordinates.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns The entity's forward axis in world coordinates.
 */
declare function GetEntityForwardVector(entity: Entity): Vector3;
/**
 * Returns the normalized local X axis expressed in world coordinates.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns The normalized local X axis expressed in world coordinates.
 */
declare function GetEntityForwardVectorYx(entity: Entity): Vector3;
/**
 * Resolves an indexed script item to its world entity. An item that does not exist gives a null reference.
 * @param item Script item index. Use an item obtained from an indexed item query.
 * @returns A world entity handle for the indexed item, or a null reference when there is none.
 */
declare function GetEntityFromItem(item: number): Entity;
/**
 * Resolves the linked entity of an entry. The result starts as a null entity reference.
 * @param linkId Nonzero point link key.
 * @returns An entity reference, or zero for a null reference.
 */
declare function GetEntityFromScenarioPointLink(linkId: number): Entity;
/**
 * Finds the entity of a state.
 * @param stateName The name of a state: 'player:3', 'entity:16777223' or 'global'.
 * @returns The entity, or 0 when it is not in your world.
 */
declare function GetEntityFromStateBagName(stateName: string): Entity;
/**
 * Returns the entity's heading in degrees, normalized to one turn.
 * @param entity World entity to inspect or modify.
 * @returns The entity's heading in degrees, normalized to one turn.
 */
declare function GetEntityHeading(entity: Entity): number;
/**
 * Returns the entity's current health in hit points.
 * @param entity World entity to inspect or modify.
 * @returns The entity's current health in hit points.
 */
declare function GetEntityHealth(entity: Entity): number;
/**
 * Returns a height at the specified sample point, in metres.
 * @param entity Current handle of the world entity to inspect or change.
 * @param position World position in metres, ordered x, y, z.
 * @param atTop Selects a height sampling convention. Interpretation of each switch in isolation is not confirmed yet. Seen in the game: 1.
 * @param worldSpace Selects a height sampling convention. Interpretation of each switch in isolation is not confirmed yet. Seen in the game: 1.
 * @returns A height at the specified sample point, in metres.
 */
declare function GetEntityHeight(entity: Entity, position: Place, atTop?: boolean, worldSpace?: boolean): number;
/**
 * Returns the vertical distance between the entity and the reference surface, in world units.
 * @param entity World entity to inspect or modify.
 * @param heightOption true considers an additional reference height, possibly the water surface.
 * @returns The vertical distance between the entity and the reference surface, in world units.
 */
declare function GetEntityHeightAboveGround(entity: Entity, heightOption?: boolean): number;
/**
 * Reads an identifier from an inventory-related owner component. A missing owner or component yields -1.
 * @param owner Owner entity with the required inventory component.
 * @returns Signed 32-bit result.
 */
declare function GetEntityInventoryId(owner: Entity): number;
/**
 * Returns how far the entity is drawn, in metres.
 * @param entity The object, vehicle or character to look at.
 * @returns How far it is drawn, in metres: 0 to 65535, or -1 for an entity that does not exist.
 */
declare function GetEntityLodDist(entity: Entity): number;
/**
 * Returns the maximum health of the entity in hit points.
 * @param entity World entity to inspect or modify.
 * @returns The maximum health of the entity in hit points.
 */
declare function GetEntityMaxHealth(entity: Entity): number;
/**
 * Returns the entity's full 64-bit model identifier.
 * @param entity World entity to inspect or modify.
 * @returns The model's hash, like GetHashKey: `GetEntityModel(entity) == GetHashKey('akane')`. A model without a known name gives its 64-bit identity as text ('0x...'). 0 without an entity.
 */
declare function GetEntityModel(entity: Entity): number | string;
/**
 * Writes the entity at which the player is free aiming.
 * @param player Local player index returned by GetPlayerIndex().
 * @returns found (boolean) - True if the lookup succeeds. Read the separate output only for a successful lookup. ; outEntity (Entity) - Entity selected by the query.
 */
declare function GetEntityPlayerIsFreeAimingAt(player: number): [boolean, Entity];
/**
 * Returns the population classification code for the entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns The population classification code for the entity.
 */
declare function GetEntityPopulationType(entity: Entity): number;
/**
 * Returns the current damage protection bitmask.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns The current damage protection bitmask.
 */
declare function GetEntityProofs(entity: Entity): number;
/**
 * Writes the entity's orientation quaternion. Leaves all outputs unchanged if the entity cannot be found.
 * @param entity Live entity handle.
 * @returns xOut (number) - Receives the X component of the quaternion. ; yOut (number) - Receives the Y component of the quaternion. ; zOut (number) - Receives the Z component of the quaternion. ; wOut (number) - Receives the scalar W component of the quaternion.
 */
declare function GetEntityQuaternion(entity: Entity): [number, number, number, number];
/**
 * Returns the genre hash of the radio associated with the entity, or the unspecified genre.
 * @param entity Live entity handle.
 * @returns Returns the genre hash of the radio associated with the entity, or the unspecified genre.
 */
declare function GetEntityRadioGenreHash(entity: Entity): number;
/**
 * Returns the entity's Euler angles in degrees, in the requested order.
 * @param entity World entity to inspect or modify.
 * @param rotationOrder Euler order index, 0-5. Use the same order for reading and writing. Order 2 is observed. The axis sequence per index is not confirmed yet. Default is 2.
 * @returns The entity's Euler angles in degrees, in the requested order.
 */
declare function GetEntityRotation(entity: Entity, rotationOrder?: number): Vector3;
/**
 * Gives the resource whose script created an entity for every player.
 * @param entity A ped, a vehicle or an object.
 * @returns The name of the resource, or nil.
 */
declare function GetEntityScript(entity: Entity): string | null;
/**
 * Returns the magnitude of the entity's velocity in metres per second.
 * @param entity World entity to inspect or modify.
 * @returns The magnitude of the entity's velocity in metres per second.
 */
declare function GetEntitySpeed(entity: Entity): number;
/**
 * Returns the velocity components in metres per second in the selected frame.
 * @param entity Current handle of the world entity to inspect or change.
 * @param relative True expresses velocity along the entity's axes. False uses world axes. Seen in the game: 0.
 * @returns The velocity components in metres per second in the selected frame.
 */
declare function GetEntitySpeedVector(entity: Entity, relative: boolean): Vector3;
/**
 * Reads how far a dynamic entity is submerged.
 * @param entity World entity to inspect or modify.
 * @returns Submersion level. A missing entity gives 0. A value of 1 is used in the full-submersion check.
 */
declare function GetEntitySubmergedLevel(entity: Entity): number;
/**
 * Returns the entity class code, with 0 when it does not exist or is of another kind, 1 for a ped and 2 for a vehicle.
 * @param entity World entity to inspect or modify.
 * @returns The entity class code, with 0 when it does not exist or is of another kind, 1 for a ped and 2 for a vehicle.
 */
declare function GetEntityType(entity: Entity): number;
/**
 * Returns the world Z component of the entity's up axis, approximately -1 inverted and +1 upright.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns The world Z component of the entity's up axis, approximately -1 inverted and +1 upright.
 */
declare function GetEntityUprightValue(entity: Entity): number;
/**
 * Returns the entity's velocity components in metres per second.
 * @param entity World entity to inspect or modify.
 * @param componentIndex -1 reads velocity at the entity reference point. Other component indices are not confirmed yet. Default is -1.
 * @returns The entity's velocity components in metres per second.
 */
declare function GetEntityVelocity(entity: Entity, componentIndex?: number): Vector3;
/**
 * Writes two world positions describing the bounds of the entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns minOut (vector3) - First corner in world space. ; maxOut (vector3) - Opposite corner in world space.
 */
declare function GetEntityWorldPositionOfDimensions(entity: Entity): [Vector3, Vector3];
/**
 * Returns the hash of the outfit the ped is wearing.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @returns The hash of the outfit the ped is wearing.
 */
declare function GetEquippedOutfitForPed(ped: Ped): number;
/**
 * Finds the entity linked to a world event group entry.
 * @param entryKey Packed key with group in the low half and index in the high half.
 * @returns Finds the entity linked to a world event group entry.
 */
declare function GetEventGroupEntryEntity(entryKey: number | string): Entity;
/**
 * Returns a compound identifier made from two 32-bit words for the selected record.
 * @param recordId Identifier used to locate the record.
 * @returns Returns a compound identifier made from two 32-bit words for the selected record.
 */
declare function GetEventGroupEntryKeyPair(recordId: number): number | string;
/**
 * Returns the position of the chosen point of a group entry, or else the position stored in that entry, or else a zero vector.
 * @param entryKey Key of the entry found in the group.
 * @param pointIndex Zero-based point index.
 * @returns A structured 16-byte result.
 */
declare function GetEventGroupEntryPointPosition(entryKey: number, pointIndex: number): Vector3;
/**
 * Collects nearby group points in distance order after filtering attributes. Returns true for a nonempty list.
 * @param center Search center.
 * @param radius Nonnegative search radius.
 * @param groupKey Key of the group to search.
 * @param mask Mask of attributes to compare.
 * @param expected Expected masked value.
 * @param filter Additional selection criterion.
 * @returns any (boolean) - True when the list is not empty. ; points (table) - The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.
 */
declare function GetEventGroupPointsInRadiusByMask(center: Place, radius: number, groupKey: number, mask: number, expected: number, filter: number): [boolean, any];
/**
 * Builds a collection result using two selectors and an optional filter. A zero filter admits all entries.
 * @param firstId First collection classification key.
 * @param secondId Second collection classification key.
 * @param filter Optional filter, zero allows all entries.
 * @returns 64-bit value.
 */
declare function GetFilteredCollectables(firstId: number, secondId: number, filter: number): number | string;
/**
 * Reads the world position of the camera that supplies the final rendered view.
 * @returns Final camera world position in metres.
 */
declare function GetFinalRenderedCamCoord(): Vector3;
/**
 * Returns the far clipping distance of the final rendered view.
 * @returns Returns the far clipping distance of the final rendered view.
 */
declare function GetFinalRenderedCamFarClip(): number;
/**
 * Returns the field of view of the final rendered camera.
 * @returns The field of view of the final rendered camera.
 */
declare function GetFinalRenderedCamFov(): number;
/**
 * Returns the near clipping distance of the final rendered view.
 * @returns Returns the near clipping distance of the final rendered view.
 */
declare function GetFinalRenderedCamNearClip(): number;
/**
 * Reads Euler angles for the final rendered camera.
 * @param rotationOrder Euler axis-order selector. Mode 2 is used for script cameras. Seen in the game: 2.
 * @returns Euler angles of the rendered view in degrees, in the requested order.
 */
declare function GetFinalRenderedCamRot(rotationOrder: number): Vector3;
/**
 * Returns the first entity carried by the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns The first carried entity's handle, or 0 if none is available.
 */
declare function GetFirstEntityPedIsCarrying(ped: Ped): Entity;
/**
 * Returns the first mounted entity found on the vehicle or an empty handle.
 * @param carrier Carrier vehicle equipped for this link.
 * @returns Returns the first mounted entity found on the vehicle or an empty handle.
 */
declare function GetFirstVehicleMountOccupant(carrier: Entity): Entity;
/**
 * Writes the two forced-weather keys. An unset entry gives zero.
 * @returns forcedWeather (Hash) - Forced weather, zero if unset. ; secondaryWeather (Hash) - Secondary forced weather or zero.
 */
declare function GetForcedWeather(): [number, number];
/**
 * Returns the current frame count.
 * @returns The current frame count.
 */
declare function GetFrameCount(): number;
/**
 * Returns the duration of a game frame.
 * @returns The duration of a game frame.
 */
declare function GetFrameTime(): number;
/**
 * Returns every ped or every vehicle the game has loaded around the player, whoever made them: the game, a resource or another player.
 * @param name 'CPed' for the peds (the player too), 'CVehicle' for the vehicles.
 * @returns A list of entities, in no particular order.
 */
declare function GetGamePool(name: string): any;
/**
 * Reads elapsed game time or the resource clock when running without a game host.
 * @returns Elapsed milliseconds.
 */
declare function GetGameTimer(): number;
/**
 * Reads the game timer before simulation time scaling, with the time step subject to clipping.
 * @returns Elapsed milliseconds on the unscaled, clipped game clock.
 */
declare function GetGameTimerNonScaledClipped(): number;
/**
 * Splits the time between the clock of the game and a timestamp into six parts.
 * @param timestamp Timestamp compared with the current clock, in seconds.
 * @returns seconds (integer) - The seconds. ; minutes (integer) - The minutes. ; hours (integer) - The hours. ; dayOffset (integer) - The days. ; month (integer) - The months. ; yearOffset (integer) - The years.
 */
declare function GetGameTimestampDifferenceParts(timestamp: number): [number, number, number, number, number, number];
/**
 * Splits a timestamp into six parts. The day is reduced by one and the year by 1970.
 * @param timestamp Game timestamp to split.
 * @returns seconds (integer) - Seconds. ; minutes (integer) - Minutes. ; hours (integer) - Hours. ; dayOffset (integer) - Day of month minus one. ; month (integer) - Internal month value. ; yearOffset (integer) - Year minus 1970.
 */
declare function GetGameTimestampParts(timestamp: number): [number, number, number, number, number, number];
/**
 * Returns the world position of the gameplay camera.
 * @returns The world position of the gameplay camera.
 */
declare function GetGameplayCamCoord(): Vector3;
/**
 * Returns the gameplay camera's field of view.
 * @returns The gameplay camera's field of view.
 */
declare function GetGameplayCamFov(): number;
/**
 * Returns the gameplay camera's relative horizontal angle.
 * @returns The gameplay camera's relative horizontal angle.
 */
declare function GetGameplayCamRelativeHeading(): number;
/**
 * Returns the gameplay camera's relative vertical angle.
 * @returns The gameplay camera's relative vertical angle.
 */
declare function GetGameplayCamRelativePitch(): number;
/**
 * Returns the gameplay camera's Euler angles in degrees.
 * @param rotationOrder Euler order index, 0-5. Use the same order for reading and writing. Order 2 is observed. The axis sequence per index is not confirmed yet. Default is 2.
 * @returns The gameplay camera's Euler angles in degrees.
 */
declare function GetGameplayCamRot(rotationOrder?: number): Vector3;
/**
 * Reports whether GPS found a route for the map destination.
 * @returns True if GPS found a route for the map destination, otherwise false.
 */
declare function GetGpsBlipRouteFound(): boolean;
/**
 * Returns the length of the current GPS route as a whole number of metres.
 * @returns Route distance truncated to a whole world-distance unit.
 */
declare function GetGpsBlipRouteLength(): number;
/**
 * Returns the length of the route in the selected GPS slot, including its fractional part.
 * @param slot GPS route slot to check, zero or one in observed calls.
 * @returns Single-precision number. Reads a floating-point value from the view selected by index.
 */
declare function GetGpsRouteLengthInSlot(slot: number): number;
/**
 * Returns the number of GPS route points in the selected slot.
 * @param slot GPS slot from 0 to 3.
 * @returns Returns the number of GPS route points in the selected slot.
 */
declare function GetGpsRoutePointCountInSlot(slot: number): number;
/**
 * Returns the selected GPS setting or its fallback value.
 * @param selector Select zero or one.
 * @returns Signed 32-bit result.
 */
declare function GetGpsRouteSetting(selector: number): number;
/**
 * Samples ground elevation and surface normal at a world point. The return value indicates a hit.
 * @param position World-space location as x, y and z in metres.
 * @returns found (boolean) - True for a successful query. Consume the output fields only on success. ; groundZ (number) - Ground elevation if found is true. ; normal (vector3) - Surface normal at the contact point.
 */
declare function GetGroundZAndNormalFor3dCoord(position: Place): [boolean, number, Vector3];
/**
 * Reads the group's formation identifier.
 * @param group Script group handle from CreateGroup or GetPedGroupIndex.
 * @returns Group's formation identifier.
 */
declare function GetGroupFormation(group: Group): number;
/**
 * Returns the leader of the ped's group or a null handle if the lookup fails.
 * @param ped Current ped handle.
 * @returns Returns the associated entity resolved through the ped's interaction component, or a null reference.
 */
declare function GetGroupLeaderFromPed(ped: Ped): Entity;
/**
 * Writes leader presence and follower count for a group.
 * @param group Script group handle from CreateGroup or GetPedGroupIndex.
 * @returns hasLeader (integer) - 1 if the group has a leader, otherwise 0. ; followerCount (integer) - Number of members excluding the leader.
 */
declare function GetGroupSize(group: Entity): [number, number];
/**
 * Checks whether the player has discovered this character name.
 * @param player Local player index returned by GetPlayerIndex().
 * @param discoveryType Category of the name-discovery record. Seen in the game: 0, 3.
 * @param discoveryHash Identifier of the discoverable character name.
 * @returns true if the player has discovered this character name, otherwise false.
 */
declare function GetHasPlayerDiscoveredCharacterNameSp(player: number, discoveryType: number, discoveryHash: Hash): boolean;
/**
 * Computes the case-insensitive 32-bit JOAAT of a name or converts an integer to its signed low 32 bits.
 * @param name Name to hash or integer hash to normalize.
 * @returns Signed 32-bit hash. Unsupported input returns 0.
 */
declare function GetHashKey(name: number | string): number;
/**
 * Reads the name hash of the game script currently executing.
 * @returns Name hash of the currently executing game program.
 */
declare function GetHashOfThisScriptName(): number;
/**
 * Returns the hash of the program running on this game script thread.
 * @param threadId ID of a game script thread returned by the thread iterator.
 * @returns The hash of the program running on this game script thread.
 */
declare function GetHashOfThread(threadId: number): number;
/**
 * Returns the heading in degrees corresponding to the supplied planar direction.
 * @param x X component of the direction vector.
 * @param y Y component of the direction vector.
 * @returns The heading in degrees corresponding to the supplied planar direction.
 */
declare function GetHeadingFromVector2d(x: number, y: number): number;
/**
 * Returns the bone's orientation as three Euler angles in the selected order.
 * @param entity Current handle of the world entity to inspect or change.
 * @param boneIndex Zero-based index in this skeleton. Obtain it for the same model and reject a negative lookup result.
 * @param alternatePose True first tries an alternate animated pose for the bone, with a skeleton fallback. Seen in the game: 0.
 * @param rotationOrder Euler rotation order, 0-5. Use the order used to produce the angles. Order 2 occurs with entity rotations. Seen in the game: 2.
 * @returns The bone's orientation as three Euler angles in the selected order.
 */
declare function GetHeadingOfEntityBone(entity: Entity, boneIndex: number, alternatePose: boolean, rotationOrder: number): Vector3;
/**
 * Reads the current hold-to-reel fishing setting as an integer.
 * @returns Returns the current hold-to-reel fishing setting as an integer.
 */
declare function GetHoldToReelSettingEnabled(): number;
/**
 * Projects a world position into HUD coordinates and supplies a projection status.
 * @param position World position in metres, in x, y, z order.
 * @returns status (integer) - Projection status. Zero denotes the interior case. Values 1-4 also occur for edge placement. ; screenX (number) - Projected horizontal coordinate. ; screenY (number) - Projected vertical coordinate.
 */
declare function GetHudScreenPositionFromWorldPosition(position: Place): [number, number, number];
/**
 * Returns the calling game script thread ID, or 0 without a current thread.
 * @returns The calling game script thread ID, or 0 without a current thread.
 */
declare function GetIdOfThisThread(): number;
/**
 * Returns the incident radius used by the distance check, or zero for a missing or inactive incident.
 * @param incidentId ID of the incident whose radius is needed.
 * @returns Single-precision number. Reads the first radius used by a distance check when the selected record is in state 1.
 */
declare function GetIncidentRadius(incidentId: number): number;
/**
 * Reads the search distance for an active incident. Returns zero for a missing or inactive record.
 * @param incidentId Incident identifier to check.
 * @returns Reads a floating-point property when the record is in state 1.
 */
declare function GetIncidentSearchDistance(incidentId: number): number;
/**
 * Looks up a member by its position in an item set.
 * @param memberIndex Zero-based member index, smaller than GetItemSetSize(itemSet). Seen in the game: 0.
 * @param itemSet Live set handle returned by CreateItemSet. Only destroy or clear a set you own.
 * @returns The member reference, or 0 for an invalid set, an out-of-range index or an empty entry.
 */
declare function GetIndexedItemInItemSet(memberIndex: number, itemSet: number): number;
/**
 * Looks up the interior at a world position.
 * @param position A point inside the interior, a metre above its floor: interiors.md has the floor of each one.
 * @returns The number of the interior, for the other functions of interiors.
 */
declare function GetInteriorAtCoords(position: Place): number;
/**
 * Looks up the interior at a position using a type filter. The filter is a full 64-bit type identifier.
 * @param position World-space location as x, y and z in metres.
 * @param interiorType Full 64-bit interior type identifier used to select matching interiors.
 * @returns The interior number found by the lookup.
 */
declare function GetInteriorAtCoordsWithType(position: Place, interiorType: number | string): number;
/**
 * Finds the interior using the collision information at a world point.
 * @param position World-space location as x, y and z in metres.
 * @returns The interior number found by the lookup.
 */
declare function GetInteriorFromCollision(position: Place): number;
/**
 * Returns the interior containing the entity, or zero if none is resolved.
 * @param entity Live world entity whose state is queried or changed.
 * @returns The interior number found by the lookup.
 */
declare function GetInteriorFromEntity(entity: Entity): number;
/**
 * Looks up the interior associated with the main view.
 * @returns The interior number found by the lookup.
 */
declare function GetInteriorFromPrimaryView(): number;
/**
 * Writes the interior's location and name key.
 * @param interior Identifier returned by an interior lookup.
 * @returns positionOut (vector3) - Resulting world position. ; nameKey (int64) - 64-bit name key.
 */
declare function GetInteriorLocationAndNamehash(interior: number): [Vector3, number | string];
/**
 * Copies the inventory item GUID for a category numbered 0 through 12. Supply storage for four 32-bit words.
 * @param inventoryId ID of the inventory to use.
 * @param categoryIndex Category index from 0 through 12.
 * @returns found (boolean) - True if an instance was found for this category. ; guidOut (bytes[16]) - Instance ID as four 32-bit words.
 */
declare function GetInventoryCategoryItemGuid(inventoryId: number, categoryIndex: number): [boolean, string];
/**
 * Returns the selected child key for a compatible inventory entry.
 * @param inventoryId Identifier of the inventory supplying the selected entry.
 * @param entryKey Lookup key for an entry in the selected collection.
 * @param index Index into the selected sequence. The upper bound depends on the sequence.
 * @returns A value of type integer.
 */
declare function GetInventoryChildEntryKeyAtIndex(inventoryId: number, entryKey: number, index: number): number;
/**
 * Returns the identifier of the current item of an inventory.
 * @param inventoryId Identifier of the inventory supplying the selected entry.
 * @returns guid (bytes[16]) - The identifier of the item.
 */
declare function GetInventoryCurrentItemGuid(inventoryId: number): string;
/**
 * Returns the entity associated with an inventory, or a null reference when no entity is available.
 * @param inventoryId Identifies the inventory or entry to resolve.
 * @returns Entity reference. Returns the entity associated with an inventory, or a null reference when no entity is available.
 */
declare function GetInventoryEntity(inventoryId: number): Entity;
/**
 * Builds a script collection from a resolved inventory entry. Zero indicates that no collection was returned.
 * @param inventoryId Identifies the inventory or entry to resolve.
 * @param entryId Identifier of the registry entry.
 * @returns 64-bit value. Zero indicates that no collection was returned.
 */
declare function GetInventoryEntryScriptCollection(inventoryId: number, entryId: number): number | string;
/**
 * Returns the inventory ID stored for a collection. Returns -1 for a released or out-of-range collection.
 * @param inventoryCollection Handle of an active inventory collection from 0 to 4.
 * @returns Returns the inventory ID stored for a collection. Returns -1 for a released or out-of-range collection.
 */
declare function GetInventoryIdFromCollection(inventoryCollection: number): number;
/**
 * Looks up an inventory ID by key. Returns -1 if the key is missing.
 * @param inventoryKey 32-bit name hash.
 * @returns Signed 32-bit result.
 */
declare function GetInventoryIdFromKey(inventoryKey: Hash): number;
/**
 * Looks up the instances of an item by its definition.
 * @param inventoryId Identifier of the inventory to search.
 * @param itemKey Definition key for the requested item.
 * @param selector 32-bit integer. Its domain is not confirmed yet.
 * @returns found (boolean) - True when the game found it. ; guids (int64) - The list of identifiers, as the game keeps it.
 */
declare function GetInventoryItemGuidsByItemKey(inventoryId: number, itemKey: number, selector: number): [boolean, number | string];
/**
 * Looks up the instances of an item with a filter.
 * @param inventoryId Identifier of the inventory to search.
 * @param itemKey Definition key for the requested item.
 * @param selector 32-bit integer. Its domain is not confirmed yet.
 * @returns found (boolean) - True when the game found it. ; guids (int64) - The list of identifiers, as the game keeps it.
 */
declare function GetInventoryItemGuidsByPath(inventoryId: number, itemKey: number, selector: number): [boolean, number | string];
/**
 * Builds a structured managed output from four selectors. Item path lookups occur alongside this operation.
 * @param inventoryId Identifier of the inventory to search.
 * @param arg2 32-bit integer. Its domain is not confirmed yet.
 * @param itemKey Item definition key.
 * @param arg4 32-bit integer. Its domain is not confirmed yet.
 * @returns any (boolean) - True when the list is not empty. ; list (table) - The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.
 */
declare function GetInventoryItemPathData(inventoryId: number, arg2: number, itemKey: number, arg4: number): [boolean, any];
/**
 * Writes the root item's 16-byte identifier when the inventory and root entry exist. Failure leaves the output intact.
 * @param inventoryId ID of the inventory to use.
 * @returns itemGuid (bytes[16]) - Instance ID as four 32-bit words.
 */
declare function GetInventoryRootItemGuid(inventoryId: number): string;
/**
 * Reads a three-word transaction entry in state 5 or 6. The third output is optional. Indices are checked against the entry count.
 * @param inventoryId ID of the inventory to use.
 * @param transactionId Transaction ID in this inventory.
 * @param entryIndex Zero-based entry index.
 * @returns success (boolean) - True when the documented test succeeds, otherwise false. ; firstOutput (uint32) - First detail word, meaning unknown. ; secondOutput (uint32) - Second detail word, meaning unknown. ; thirdOutput (uint32) - Third detail word, meaning unknown.
 */
declare function GetInventoryTransactionDetail(inventoryId: number, transactionId: number, entryIndex: number): [boolean, number, number, number];
/**
 * Copies details of an indexed transaction entry while the transaction is in state 5 or 6. Output includes two GUIDs, quantity and change.
 * @param inventoryId ID of the inventory to use.
 * @param transactionId Transaction ID in this inventory.
 * @param entryIndex Zero-based entry index.
 * @returns success (boolean) - True if the entry was copied. ; entryOut (bytes[72]) - Entry with IDs, quantity and change.
 */
declare function GetInventoryTransactionEntry(inventoryId: number, transactionId: number, entryIndex: number): [boolean, string];
/**
 * Copies a four-word transaction summary for a transaction in state 5 or 6. Two words give the counts of detail tables.
 * @param inventoryId ID of the inventory to use.
 * @param transactionId Transaction ID in this inventory.
 * @returns success (boolean) - True if the transaction summary is available. ; headerOut (bytes[16]) - Summary with both table sizes.
 */
declare function GetInventoryTransactionInfo(inventoryId: number, transactionId: number): [boolean, string];
/**
 * Tells what became of a change asked to an inventory.
 * @param inventoryId The inventory, from InventoryGetInventoryIdFromPed.
 * @param transactionId The number a function like RemoveWeaponFromPedByGuid gave.
 * @returns 1 waiting, 5 done, 6 refused, 0 unknown or forgotten.
 */
declare function GetInventoryTransactionState(inventoryId: number, transactionId: number): number;
/**
 * Looks up the resource responsible for the current cross-resource call.
 * @returns Calling resource name or nil outside that context.
 */
declare function GetInvokingResource(): string | null;
/**
 * Tests whether the entity represents an animal.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the entity represents an animal.
 */
declare function GetIsAnimal(entity: Entity): boolean;
/**
 * Tests whether the entity is a bird.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the entity is a bird.
 */
declare function GetIsBird(entity: Entity): boolean;
/**
 * Checks whether an entity is classified as carriable.
 * @param entity World entity affected by the operation.
 * @returns true if an entity is classified as carriable, otherwise false.
 */
declare function GetIsCarriableEntity(entity: Entity): boolean;
/**
 * Checks whether the vehicle has an entry for the requested door.
 * @param vehicle Current vehicle handle.
 * @param doorId Door identifier to look up on the vehicle.
 * @returns The outcome of the test described here.
 */
declare function GetIsDoorValid(vehicle: Vehicle, doorId: number): boolean;
/**
 * Checks for a dispute involving the ped. A zero target accepts any opponent, and some states can return true without checking the second ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param targetPed Other ped involved in the operation.
 * @returns true if the ped is in a dispute with the other ped, otherwise false.
 */
declare function GetIsPedInDisputeWithPed(ped: Ped, targetPed: Ped): boolean;
/**
 * Checks whether the ped is running the specified task.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param taskIndex Task index to check for this ped. Common observed values include 13, 7, 0, 2, 3, 4, 5, 8.
 * @returns true if the ped is running the specified task, otherwise false.
 */
declare function GetIsTaskActive(ped: Ped, taskIndex: number): boolean;
/**
 * Checks whether the vehicle engine is running.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @returns true if the vehicle engine is running, otherwise false.
 */
declare function GetIsVehicleEngineRunning(vehicle: Vehicle): boolean;
/**
 * Reads the current amount associated with an interaction item, or zero if unavailable.
 * @param entity Live entity handle.
 * @returns Reads the current amount associated with an interaction item, or zero if unavailable.
 */
declare function GetItemInteractionAmount(entity: Entity): number;
/**
 * Reads an interaction item's reference capacity, or zero if unavailable.
 * @param entity Live entity handle.
 * @returns Reads an interaction item's reference capacity, or zero if unavailable.
 */
declare function GetItemInteractionCapacity(entity: Entity): number;
/**
 * Returns the entity used in the ped's selected item interaction.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param slotIndex Interaction slot to query on the ped. Seen in the game: 0.
 * @returns The entity used in the ped's selected item interaction.
 */
declare function GetItemInteractionEntityFromPed(ped: Ped, slotIndex: number): Entity;
/**
 * Returns the fraction of the interaction item that is full, capped at one. Missing or zero capacity returns zero.
 * @param entity Live entity handle.
 * @returns Returns the fraction of the interaction item that is full, capped at one. Missing or zero capacity returns zero.
 */
declare function GetItemInteractionFillRatio(entity: Entity): number;
/**
 * Returns the item identifier for the ped's interaction.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param taskOption Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @returns The item identifier for the ped's interaction.
 */
declare function GetItemInteractionItemId(ped: Ped, taskOption?: boolean): number;
/**
 * Returns the current item-interaction state code.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @returns The current item-interaction state code.
 */
declare function GetItemInteractionState(ped: Ped): number;
/**
 * Counts inventory quantities using the item's role-level rules.
 * @param inventoryId Inventory identifier, obtainable from InventoryGetInventoryIdFromPed. An unavailable inventory can be reported as -1.
 * @param itemHash Item definition key. Use the registered name or its 32-bit hash.
 * @param roleKey Optional role level key. Zero lets the engine determine the rule from the item.
 * @returns Accumulated quantity under the selected rule, or zero for an unavailable inventory. A value of -1 can propagate through the count. What it means in the game is not known yet.
 */
declare function GetItemRoleMaxLevelCount(inventoryId: number, itemHash: Hash, roleKey?: Hash): number | string;
/**
 * Counts the members of an item set.
 * @param itemSet Live set handle returned by CreateItemSet. Only destroy or clear a set you own.
 * @returns Current number of entries, or zero for an invalid set. The cleanup mode can remove expired entries first.
 */
declare function GetItemSetSize(itemSet: number): number;
/**
 * Reads the maximum item count configured for a slot, falling back to the default entry.
 * @param itemHash Item definition key. Use the registered name or its 32-bit hash.
 * @param slotHash Slot definition key. It identifies a named position on an inventory item or its category. Seen in the game: 0xE2F17C38.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns Capacity in item units. Zero is returned when no item definition or applicable capacity exists.
 */
declare function GetItemSlotMaxCount(itemHash: Hash, slotHash: Hash, reserved?: number): number;
/**
 * Reads the type code of an indexed item.
 * @param item Script item index. Use an item obtained from an indexed item query.
 * @returns Item type code from 0 through 13. Known values include 0 for unknown, 2 for a generic volume, 3 for a sphere, 4 for a box, 5 for an aggregate and 6 for a cylinder.
 */
declare function GetItemType(item: number): number;
/**
 * Returns the entity targeted by the ped's vehicle-jacking action.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns Handle of the jacking target, or 0 if there is no target.
 */
declare function GetJackTarget(ped: Ped): Entity;
/**
 * Returns a key identifying the entity's interior room, or zero when unavailable.
 * @param entity Live world entity whose state is queried or changed.
 * @returns The numeric room key associated with this entity.
 */
declare function GetKeyForEntityInRoom(entity: Entity): number;
/**
 * Returns the key that runs a command right now: the one the player chose in the game's settings, or yours.
 * @param commandName The command given to RegisterKeyMapping, with its + if it has one.
 * @param device The device given to RegisterKeyMapping: 'keyboard', 'mouse_button', 'mouse_wheel' or 'pad_digitalbutton'.
 * @returns label (string?) - The key as the player reads it. nil: this command has no key on this device. ; name (string?) - Its name, as RegisterKeyMapping takes it. nil: this key has no name there.
 */
declare function GetKeyMappingKey(commandName: string, device: string): [string | null, string | null];
/**
 * Reads a text of the game: a name, a subtitle, a line of a menu.
 * @param label The text, by the name of its label or its hash.
 * @returns The text, in the language of the player; 'NULL' when the game has none.
 */
declare function GetLabelText(label: Hash): string;
/**
 * Returns the player's current vehicle, including as a passenger, or the last recorded vehicle. Returns zero if neither is available.
 * @returns The last driven vehicle reference.
 */
declare function GetLastDrivenVehicle(): Vehicle;
/**
 * Returns the last entity to damage the victim, or an empty reference.
 * @param victim Entity whose damage history is checked.
 * @returns Returns the last entity to damage the victim, or an empty reference.
 */
declare function GetLastEntityToDamageEntity(victim: Entity): Entity;
/**
 * Returns the ped that last occupied a seat.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param seatIndex Seat relative to the driver. -1 selects the driver and 0 the first passenger. Available seats depend on the model. Seen in the game: -1.
 * @returns The ped that last occupied a seat.
 */
declare function GetLastPedInVehicleSeat(vehicle: Vehicle, seatIndex: number): Ped;
/**
 * Returns a numeric key derived from the ped's last speech, or zero when there is no usable speech component.
 * @param ped Ped whose speech, audio or path state is used. Supply a live ped handle.
 * @returns Numeric key of the last speech or zero if unavailable.
 */
declare function GetLastPlayedSpeechForPed(ped: Ped): number;
/**
 * Tests for a line-plane intersection and provides the intersection parameter.
 * @param lineStart Starting point in world coordinates.
 * @param lineEnd Endpoint in world coordinates.
 * @param planePoint A point on the plane, in the same coordinate system as the line.
 * @param planeNormal Direction perpendicular to the plane. Supply a nonzero vector.
 * @returns intersects (boolean) - True for a successful query. Consume the output fields only on success. ; fractionOut (number) - Line parameter, between 0 and 1 on the segment.
 */
declare function GetLinePlaneIntersection(lineStart: Place, lineEnd: Place, planePoint: Place, planeNormal: Place): [boolean, number];
/**
 * Tells which version of Macca runs the script, to use a novelty only where it exists.
 * @returns The version of Macca on this side, such as '0.4.1'.
 */
declare function GetMaccaVersion(): string;
/**
 * Checks which tracking categories match for two peds.
 * @param ped Ped whose reaction, profile or event history is used.
 * @param target Second ped in the test.
 * @param mask Candidate categories in the low 51 bits.
 * @param testOption Option passed to each category test. What it means in the game is not known yet.
 * @returns matched (boolean) - True if at least one category matched. ; matchedMask (int64) - Matching bits from the mask, zero if none.
 */
declare function GetMatchingPedTrackerCategories(ped: Ped, target: Entity, mask: number | string, testOption?: boolean): [boolean, number | string];
/**
 * Looks up the character's ammunition limit for a weapon definition.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @param weaponHash Weapon definition name or hash, for example weaponspec_autorifle_special_default.
 * @returns found (boolean) - True if the weapon definition exists. The limit may be zero. ; outMax (integer) - Maximum ammunition for this weapon.
 */
declare function GetMaxAmmo(ped: Ped, weaponHash: Hash): [boolean, number];
/**
 * Returns the weapon's magazine capacity in rounds.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param weaponHash Weapon definition name or 32-bit hash from the weapons catalogue.
 * @returns The weapon's magazine capacity in rounds.
 */
declare function GetMaxAmmoInClip(ped: Ped, weaponHash: Hash): number;
/**
 * Computes magazine capacity from the ped and item key.
 * @param ped Ped whose component is accessed.
 * @param itemKey Item definition key.
 * @returns Signed 32-bit result.
 */
declare function GetMaxAmmoInClipByItemKey(ped: Ped, itemKey: number): number;
/**
 * Returns 32, the apparent limit for local photos.
 * @returns Returns 32.
 */
declare function GetMaxNumberOfLocalPhotos(): number;
/**
 * Returns the current wanted-level ceiling in stars.
 * @returns The current wanted-level ceiling in stars.
 */
declare function GetMaxWantedLevel(): number;
/**
 * Returns the ped targeted in melee.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns Handle of the ped targeted by the melee action, or 0 if there is no target.
 */
declare function GetMeleeTargetForPed(ped: Ped): Ped;
/**
 * Returns the state code of the local metro route.
 * @returns The state code of the local metro route.
 */
declare function GetMetroTrainRouteState(): number;
/**
 * Returns the number of real milliseconds per in-game minute.
 * @returns The number of real milliseconds per in-game minute.
 */
declare function GetMillisecondsPerGameMinute(): number;
/**
 * Gets the opposite corners of the model's local bounding box. An unknown model leaves both outputs unchanged.
 * @param modelHash 64-bit model ID.
 * @returns minimum (vector3) - Lower corner in model space. ; maximum (vector3) - Upper corner in model space.
 */
declare function GetModelDimensions(modelHash: Hash): [Vector3, Vector3];
/**
 * Lists the outfits a character can wear. Give any of them to SetPedOutfit.
 * @param model A character or animal model, its name or its hash.
 * @returns Array starting at 1, in the order of the game: the name of each outfit ("outfit_01"), or its hash (signed 32-bit) when the name is unknown. Empty for a model the list does not know.
 */
declare function GetModelOutfits(model: Hash): (number | string)[];
/**
 * Returns the zero-based month of a nonnegative timestamp in seconds since 1 January 1970. January is 0 and December is 11.
 * @param timestamp Whole seconds since 1 January 1970. Calendar component queries are established for nonnegative values.
 * @returns Signed 32-bit integer. Returns the zero-based month of a nonnegative timestamp in seconds since 1 January 1970.
 */
declare function GetMonthFromTimestamp(timestamp: number): number;
/**
 * Returns music playback time in whole milliseconds, or -1 when unavailable.
 * @returns Whole milliseconds, or -1 if unavailable.
 */
declare function GetMusicPlaytime(): number;
/**
 * Names the district around a place, or its town, or its area.
 * @param x X world coordinate.
 * @param y Y world coordinate.
 * @param z Z world coordinate.
 * @returns The name, in the language of the player; an empty text at sea.
 */
declare function GetNameOfZone(x: number, y: number, z: number): string;
/**
 * Gets the remaining route distance and whether the route is ready.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @returns status (uint32) - The state of the route, as a code. ; distance (number) - The distance left. ; ready (integer) - 1 when the route is ready, otherwise 0.
 */
declare function GetNavmeshRouteDistanceRemaining(ped: Ped): [number, number, number];
/**
 * Returns the result code of the ped's navigation route request.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @returns The result code of the ped's navigation route request.
 */
declare function GetNavmeshRouteResult(ped: Ped): number;
/**
 * Reads the synchronized network clock when available.
 * @returns Network time in milliseconds, or nil.
 */
declare function GetNetworkTime(): number | null;
/**
 * Tells how much the network clock can be trusted.
 * @returns nil without a synchronized clock. Otherwise: the network time (ms), the age of the last measure (ms), the round trip (ms), the uncertainty (ms), true while the clock is followed, and the correction still being applied (ms).
 */
declare function GetNetworkTimeStatus(): [number | null, number, number, number, boolean, number];
/**
 * Returns the next key in the volume list, wrapping after the last entry. Uses a fallback selection if the key is missing.
 * @param volumeKey Volume record key.
 * @param key Current key in the sequence.
 * @returns A value of type uint32.
 */
declare function GetNextVolumeEntryKey(volumeKey: number, key: number): number;
/**
 * Returns the name key of the next weather type.
 * @returns The 32-bit key naming the next weather type.
 */
declare function GetNextWeatherTypeHashName(): number;
/**
 * Gets a nearby node by rank and returns its ID, heading and lane count.
 * @param position World-space location as x, y and z in metres.
 * @param rank Rank of the candidate node in the proximity search.
 * @param nodeFlags Bit mask selecting navigation options. The complete bit assignments are not confirmed yet.
 * @returns nodeId (integer) - A vehicle node ID, or -1 when the search fails. ; heading (number) - Heading at the selected point. ; laneCount (integer) - Lane count for the selected direction.
 */
declare function GetNthClosestVehicleNodeIdWithHeading(position: Place, rank: number, nodeFlags?: number): [number, number, number];
/**
 * Returns the carriage count specified by a train configuration.
 * @param configHash 32-bit configuration identifier.
 * @returns The carriage count specified by a train configuration.
 */
declare function GetNumCarsFromTrainConfig(configHash: Hash): number;
/**
 * Returns the number of free ped slots in the population pool.
 * @returns The number of free ped slots in the population pool.
 */
declare function GetNumFreeSlotsInPedPool(): number;
/**
 * Says how many models a group of people has. The game puts such a group in each place: a crowd, a gang, the staff of a hotel.
 * @param populationSet A group of people who go together, by its name or its hash, for example 0xA06EFE5F, the crowd of the Mud Club.
 * @returns How many models it has, or 0 when the game has no such group.
 */
declare function GetNumModelsInPopulationSet(populationSet: Hash): number;
/**
 * Reads the number of ambient peds requested by the current game script.
 * @returns Requested number of ambient peds for the current script, 0-255.
 */
declare function GetNumReservedAmbientPedsDesired(): number;
/**
 * Reads the number of reserved ambient peds currently ready.
 * @returns Number of reserved ambient peds currently ready.
 */
declare function GetNumReservedAmbientPedsReady(): number;
/**
 * Counts the manifest values belonging to a metadata key.
 * @param resourceName Registered resource name, such as GetCurrentResourceName().
 * @param key Key name within the current store or metadata collection.
 * @returns Number of entries, or 0 when none are found.
 */
declare function GetNumResourceMetadata(resourceName: string, key: string): number;
/**
 * Counts resources in the resource catalogue.
 * @returns Resource count including stopped resources.
 */
declare function GetNumResources(): number;
/**
 * Returns the number of unlocked radio stations.
 * @returns The current number of unlocked stations.
 */
declare function GetNumUnlockedRadioStations(): number;
/**
 * Counts recorded bullet impacts on the entity using the selected filters.
 * @param entity Live world entity whose state is queried or changed.
 * @param playerOnly Most likely: count only the bullets of the player. Not confirmed yet.
 * @param filterB Independent filtering switch at this position. Its selection rule is not confirmed yet.
 * @returns Integer impact count under the selected filters.
 */
declare function GetNumberOfBulletsImpactedEntity(entity: Entity, playerOnly: boolean, filterB: boolean): number;
/**
 * Counts active fires within the specified distance.
 * @param position World coordinates in metres, in x, y, z order.
 * @param radius Search distance from the centre in world metres. Use a nonnegative radius.
 * @returns Number of matching fires, including a fire on the radius boundary.
 */
declare function GetNumberOfFiresInRange(position: Place, radius: number): number;
/**
 * Builds the filtered selection for the current script and returns its length.
 * @param group Queue group, 0 through 8.
 * @returns Selected entries. An empty filter returns zero.
 */
declare function GetNumberOfScriptEvents(group: number): number;
/**
 * Returns the number of registered vehicle doors, or zero if the list is missing.
 * @param vehicle Vehicle to inspect or change.
 * @returns Returns the number of registered vehicle doors, or zero if the list is missing.
 */
declare function GetNumberOfVehicleDoors(vehicle: Vehicle): number;
/**
 * Returns the fragment damage-health reading for the object.
 * @param object Handle of the world object. Fragment operations require a destructible object.
 * @param healthOptionA True divides a current whole-object measurement by its reference value. False calculates a fraction across fragment entries.
 * @param healthOptionB Selects which entries contribute to the per-fragment fraction when healthOptionA is false. The exact category is not confirmed yet.
 * @returns The fragment damage-health reading for the object.
 */
declare function GetObjectFragmentDamageHealth(object: Prop, healthOptionA?: boolean, healthOptionB?: boolean): number;
/**
 * Returns the object a member of a set stands for.
 * @param item What GetIndexedItemInItemSet returns.
 * @returns The object, or 0 when the member is something else.
 */
declare function GetObjectFromIndexedItem(item: number): Entity;
/**
 * Returns the object's tint index. Zero can also mean an invalid object.
 * @param object World object to check.
 * @returns Returns the object's tint index. Zero can also mean an invalid object.
 */
declare function GetObjectTintIndex(object: Entity): number;
/**
 * Returns the world position obtained by rotating the local offset about the vertical axis and adding the origin.
 * @param origin World position in metres, ordered x, y, z.
 * @param heading Heading around the vertical axis, in degrees. Seen in the game: 0.
 * @param offset Displacement from the reference origin along its axes, in metres.
 * @returns The world position obtained by rotating the local offset about the vertical axis and adding the origin.
 */
declare function GetOffsetFromCoordAndHeadingInWorldCoords(origin: Place, heading: number, offset: Place): Vector3;
/**
 * Returns the local offset of a world point from the entity's origin, in metres.
 * @param entity Current handle of the world entity to inspect or change.
 * @param position World position in metres, ordered x, y, z.
 * @returns The local offset of a world point from the entity's origin, in metres.
 */
declare function GetOffsetFromEntityGivenWorldCoords(entity: Entity, position: Place): Vector3;
/**
 * Returns the world position of a point specified in the entity's local axes.
 * @param entity Current handle of the world entity to inspect or change.
 * @param offset Displacement from the reference origin along its axes, in metres.
 * @returns The world position of a point specified in the entity's local axes.
 */
declare function GetOffsetFromEntityInWorldCoords(entity: Entity, offset: Place): Vector3;
/**
 * Gives what the player wrote.
 * @returns The text, or nil when the player is still typing or cancelled.
 */
declare function GetOnscreenKeyboardResult(): string | null;
/**
 * Returns the carry configuration identifier for the selected slot, or zero if unavailable.
 * @param entity Current handle of the world entity to inspect or change.
 * @param carrySlot Carry configuration slot from 0 through 2.
 * @returns The carry configuration identifier for the selected slot, or zero if unavailable.
 */
declare function GetOptimalCarryConfig(entity: Entity, carrySlot: number): number;
/**
 * Looks up the story identity of the protagonist's partner.
 * @returns Partner identity hash, or 0 when unavailable.
 */
declare function GetPartnerCharacterHash(): number;
/**
 * Returns the partner's world ped, or 0 if the partner is absent.
 * @returns The partner's world ped, or 0 if the partner is absent.
 */
declare function GetPartnerCharacterPed(): Ped;
/**
 * Interpolates a world position at the requested distance along the path. A second vector output is optional.
 * @param pathId Identifier used to resolve the path.
 * @param distance Distance measured along the path. The conversion to metres is not confirmed yet.
 * @returns found (boolean) - True if the path could be sampled. ; positionOut (vector3) - Resulting world position. ; optionalVector (vector3) - Second interpolated vector, likely the direction.
 */
declare function GetPathPositionAtDistance(pathId: number, distance: number): [boolean, Vector3, Vector3];
/**
 * Returns the ped's shooting accuracy setting.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @returns The ped's shooting accuracy setting.
 */
declare function GetPedAccuracy(ped: Ped): number;
/**
 * Returns the number of reserve rounds of the requested ammunition type.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param ammoType Ammunition type name or hash. Obtain it with GetPedAmmoTypeFromWeapon.
 * @returns The number of reserve rounds of the requested ammunition type.
 */
declare function GetPedAmmoByType(ped: Ped, ammoType: Hash): number;
/**
 * Returns the ammunition type hash for this weapon on this ped.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param weaponHash Weapon definition name or 32-bit hash from the weapons catalogue.
 * @returns The ammunition type hash for this weapon on this ped.
 */
declare function GetPedAmmoTypeFromWeapon(ped: Ped, weaponHash: Hash): number;
/**
 * Returns the ped handle of the group leader.
 * @param group Ped group handle, such as the result of GetPedGroupIndex.
 * @returns The ped handle of the group leader.
 */
declare function GetPedAsGroupLeader(group: Group): Ped;
/**
 * Returns the ped in the specified group-member slot.
 * @param group Script group handle from CreateGroup or GetPedGroupIndex.
 * @param memberIndex Slot in the group's member list.
 * @returns Handle of the group member at that slot, or 0 when absent.
 */
declare function GetPedAsGroupMember(group: Group, memberIndex: number): Ped;
/**
 * Reads a boolean from an alternate blackboard channel. A missing ped returns false.
 * @param ped Current ped handle.
 * @param key Hash of the ped's blackboard key.
 * @returns Reads a boolean from an alternate blackboard channel. A missing ped returns false.
 */
declare function GetPedBlackboardAlternateBool(ped: Ped, key: Hash): boolean;
/**
 * Reads a hash from an alternate blackboard channel, or zero for a missing ped.
 * @param ped Current ped handle.
 * @param key Hash of the ped's blackboard key.
 * @returns Reads a hash from an alternate blackboard channel, or zero for a missing ped.
 */
declare function GetPedBlackboardAlternateHash(ped: Ped, key: Hash): number;
/**
 * Reads the Boolean blackboard value associated with a key.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param key 32-bit blackboard key. Use the same key and value type for subsequent reads or removal. Seen in the game: 0x552A80ED.
 * @returns The Boolean value associated with the supplied key.
 */
declare function GetPedBlackboardBool(ped: Ped, key: Hash): boolean;
/**
 * Reads a floating-point value from the ped's blackboard.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param key 32-bit blackboard key. Use the same key and value type for subsequent reads or removal. Seen in the game: 0xB65EC058, 0xA0F8FEEF.
 * @returns Floating-point value from the ped's blackboard.
 */
declare function GetPedBlackboardFloat(ped: Ped, key: Hash): number;
/**
 * Reads the hash value associated with a blackboard key.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param key 32-bit blackboard key. Use the same key and value type for subsequent reads or removal.
 * @returns Hash value associated with a blackboard key.
 */
declare function GetPedBlackboardHash(ped: Ped, key: Hash): number;
/**
 * Reads an integer from the ped's blackboard, or zero for a missing ped.
 * @param ped Current ped handle.
 * @param key Hash of the ped's blackboard key.
 * @returns Reads an integer from the ped's blackboard, or zero for a missing ped.
 */
declare function GetPedBlackboardInt(ped: Ped, key: Hash): number;
/**
 * Reads the Boolean in the script channel of the ped's blackboard. The failed lookup path returns false.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param key 32-bit blackboard key. Use the same key and value type for subsequent reads or removal.
 * @returns The stored script Boolean. A failed lookup returns false.
 */
declare function GetPedBlackboardScriptBool(ped: Ped, key: Hash): boolean;
/**
 * Reads a floating-point value from the script channel of the ped's blackboard.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param key 32-bit blackboard key. Use the same key and value type for subsequent reads or removal.
 * @returns Floating-point value from the script channel of the ped's blackboard.
 */
declare function GetPedBlackboardScriptFloat(ped: Ped, key: Hash): number;
/**
 * Reads the ped's script blackboard float, multiplies it by one thousand and returns the integer part as a 32-bit value.
 * @param ped Ped whose component is accessed.
 * @param key Key for the floating-point value on the ped.
 * @returns Unsigned 32-bit result.
 */
declare function GetPedBlackboardScriptFloatScaled(ped: Ped, key: Hash): number;
/**
 * Reads a signed integer from the script channel of the ped's blackboard.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param key 32-bit blackboard key. Use the same key and value type for subsequent reads or removal.
 * @returns Signed integer from the script channel of the ped's blackboard.
 */
declare function GetPedBlackboardScriptInt(ped: Ped, key: Hash): number;
/**
 * Returns the world position of an offset in the bone's frame.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param boneId Skeleton bone identifier. GetPedBoneIndex resolves this identifier for a given skeleton. Seen in the game: 21030.
 * @param offset Translation in the local frame, in metres.
 * @returns Bone position with the local offset applied, in world coordinates. The missing-bone path starts with a zero vector.
 */
declare function GetPedBoneCoords(ped: Ped, boneId: number, offset: Place): Vector3;
/**
 * Maps a bone identifier to an index in the current skeleton. Returns -1 if the lookup fails.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param boneId Skeleton bone identifier. GetPedBoneIndex resolves this identifier for a given skeleton. Seen in the game: 11569, 21030, 56200.
 * @returns Skeleton bone index, or -1 on failure.
 */
declare function GetPedBoneIndex(ped: Ped, boneId: number): number;
/**
 * Reads the ped's brawling style identifier.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns The hash of the style that was given, even when the game has no such style: the value proves nothing.
 */
declare function GetPedBrawlingStyle(ped: Ped): number;
/**
 * Returns the cause-of-death code recorded for the ped.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @returns The cause-of-death code recorded for the ped.
 */
declare function GetPedCauseOfDeath(ped: Ped): number;
/**
 * Checks whether the ped has this combat attribute enabled.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param attributeIndex Combat attribute number, 0 through 162.
 * @returns true if the ped has this combat attribute enabled, otherwise false.
 */
declare function GetPedCombatAttribute(ped: Ped, attributeIndex: number): boolean;
/**
 * Returns the ped's combat movement mode.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns Ped's combat movement mode.
 */
declare function GetPedCombatMovement(ped: Ped): number;
/**
 * Returns the ped's combat range setting.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns Ped's combat range setting.
 */
declare function GetPedCombatRange(ped: Ped): number;
/**
 * Adds two separately capped dirt levels. The result may exceed one.
 * @param ped Current ped handle.
 * @returns Adds two separately capped dirt levels. The result may exceed one.
 */
declare function GetPedCombinedDirtLevel(ped: Ped): number;
/**
 * Reads a configuration bit from either of the ped's two flag banks. An invalid index returns false.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param flagIndex The setting, by its number: numbers.md says what 282 of them do, for example 527 (no jumping).
 * @returns true if either configuration bank has the bit set. An invalid index or missing ped returns false.
 */
declare function GetPedConfigFlag(ped: Ped, flagIndex: number): boolean;
/**
 * Returns the hash of the weapon in hand, or 0 for empty hands.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @returns The hash of the weapon in hand, or 0 for empty hands.
 */
declare function GetPedCurrentHeldWeapon(ped: Ped): number;
/**
 * Reads the ped's incident-related identifier, also used as the key in an incident update.
 * @param ped Current ped handle.
 * @returns Reads the ped's incident-related identifier, also used as the key in an incident update.
 */
declare function GetPedCurrentIncidentKey(ped: Ped): number;
/**
 * Writes the current movement blend components.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns found (boolean) - True if the lookup succeeds. Read the separate output only for a successful lookup. ; outBlendX (number) - X component of the movement blend. ; outBlendY (number) - Y component of the movement blend.
 */
declare function GetPedCurrentMoveBlendRatio(ped: Ped): [boolean, number, number];
/**
 * Returns the damage cleanliness rating recorded for the ped.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @returns The damage cleanliness rating recorded for the ped.
 */
declare function GetPedDamageCleanliness(ped: Ped): number;
/**
 * Returns a position associated with the defensive area.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param areaOption Additional area switch. What each state does is not known yet.
 * @returns World position returned for the selected defensive area.
 */
declare function GetPedDefensiveAreaPosition(ped: Ped, areaOption?: boolean): Vector3;
/**
 * Reads the identifier of a defensive volume assigned to the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param areaOption Additional area switch. What each state does is not known yet.
 * @returns Identifier of a defensive volume assigned to the ped.
 */
declare function GetPedDefensiveVolume(ped: Ped, areaOption?: boolean): number;
/**
 * Returns the ped's desired movement blend ratio.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @returns The ped's desired movement blend ratio.
 */
declare function GetPedDesiredMoveBlendRatio(ped: Ped): number;
/**
 * Returns the ped's intoxication level, or zero if the ped is absent.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @returns The ped's intoxication level, or zero if the ped is absent.
 */
declare function GetPedDrunkness(ped: Ped): number;
/**
 * Reads the effective maximum for a health entry. Returns -1 if the ped or key is missing.
 * @param ped Current ped handle.
 * @param healthKey Existing key in the health profile, matched by equality.
 * @returns Reads the effective maximum for a health entry. Returns -1 if the ped or key is missing.
 */
declare function GetPedEffectiveMaxHealthByKey(ped: Ped, healthKey: Hash): number;
/**
 * Reads the facing angle used by the ped heading test in degrees. Returns -1000 for a missing ped.
 * @param ped Current ped handle.
 * @returns Reads the facing angle used by the ped heading test in degrees. Returns -1000 for a missing ped.
 */
declare function GetPedFacingHeading(ped: Ped): number;
/**
 * Reads the fall damage scale capped by the shared setting. Returns zero without a ped.
 * @param ped Current ped handle.
 * @returns Reads the fall damage scale capped by the shared setting. Returns zero without a ped.
 */
declare function GetPedFallDamageScale(ped: Ped): number;
/**
 * Returns the ped associated with the indexed item.
 * @param item Script item index. Use an item obtained from an indexed item query.
 * @returns A world entity handle for the indexed item, or a null reference when there is none.
 */
declare function GetPedFromIndexedItem(item: number): Entity;
/**
 * Tells whether a ped is in a hold, on either side.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns Above 0 while the ped grabs or is grabbed; 0 or less otherwise.
 */
declare function GetPedGrappleState(ped: Ped): number;
/**
 * Reads the ped's grapple style.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns Ped's grapple style.
 */
declare function GetPedGrappleStyle(ped: Ped): number;
/**
 * Returns the other ped in the grapple, whether this ped is holding or being held, or zero outside supported states.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns The other ped in the grapple, or 0 when there is none.
 */
declare function GetPedGrappler(ped: Ped): Ped;
/**
 * Returns the group handle associated with the ped.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @returns The group handle associated with the ped.
 */
declare function GetPedGroupIndex(ped: Ped): Group;
/**
 * Checks for a recorded interaction with this player more recent than the specified window.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param player Local player index returned by GetPlayerIndex().
 * @param interactionId Interaction category recorded for this player and ped. Names for the numeric categories are not confirmed yet. Seen in the game: 4, 5, 7, 10, 11, 26, 31, 45, 48, 54, 59, 80, 82, 92, 94, 96, 99, 108.
 * @param windowMs Look-back interval in milliseconds. Seen in the game: 500, 600, 1000, 2000, 5000, 10000, 15000, 30000.
 * @returns true if this ped has a matching interaction with this player whose age is less than windowMs.
 */
declare function GetPedHasInteractedWithPlayer(ped: Ped, player: number, interactionId: number, windowMs: number): boolean;
/**
 * Returns the ped's height.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @returns The ped's height.
 */
declare function GetPedHeight(ped: Ped): number;
/**
 * Looks up the ped occupying the selected transport seat.
 * @param transport Live transport entity whose seats or configuration are being used.
 * @param seatIndex Seat selector for this transport. -1 maps to its first internal seat, 0 to its second. Valid seats depend on the model.
 * @returns Occupant ped handle, or 0 for an empty or invalid seat.
 */
declare function GetPedInTransportSeat(transport: Entity, seatIndex: number): Ped;
/**
 * Returns the ped occupying the selected seat, or 0 if it is empty.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param seatIndex Seat number. -1 selects the driver, passenger indices start at 0.
 * @returns The ped occupying the selected seat, or 0 if it is empty.
 */
declare function GetPedInVehicleSeat(vehicle: Vehicle, seatIndex: number): Ped;
/**
 * Returns the incident ID associated with the ped for the selected key and variant.
 * @param ped Live character reference.
 * @param entryCode Key used to select the incident for the character.
 * @param option Switch that selects a processing path. What it means in the game is not known yet.
 * @returns integer value.
 */
declare function GetPedIncidentId(ped: Ped, entryCode: number, option?: boolean): number;
/**
 * Checks whether this ped has unlimited ammunition for the weapon.
 * @param ped Handle of an existing ped.
 * @param weaponHash Hash of the weapon to check.
 * @returns Checks whether this ped has unlimited ammunition for the weapon.
 */
declare function GetPedInfiniteAmmo(ped: Ped, weaponHash: Hash): boolean;
/**
 * Checks whether the ped has unlimited ammo for all weapons.
 * @param ped Handle of an existing ped.
 * @returns Checks whether the ped has unlimited ammo for all weapons.
 */
declare function GetPedInfiniteAmmoAllWeapons(ped: Ped): boolean;
/**
 * Checks whether the ped has an unlimited clip.
 * @param ped Handle of an existing ped.
 * @returns Checks whether the ped has an unlimited clip.
 */
declare function GetPedInfiniteAmmoClip(ped: Ped): boolean;
/**
 * Reads the ped's interaction personality identifier.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns Ped's interaction personality identifier.
 */
declare function GetPedInteractionPersonality(ped: Ped): number;
/**
 * Checks whether another character is grappling this ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if another character is grappling this ped, otherwise false.
 */
declare function GetPedIsBeingGrappled(ped: Ped): boolean;
/**
 * Checks whether this ped is grappling another character.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if this ped is grappling another character, otherwise false.
 */
declare function GetPedIsGrappling(ped: Ped): boolean;
/**
 * Returns the result code for a ped and item interaction check.
 * @param ped Handle of an existing ped.
 * @param interaction Interaction key to check.
 * @param itemKey Item record key.
 * @returns Returns the result code for a ped and item interaction check.
 */
declare function GetPedItemInteractionCode(ped: Ped, interaction: Hash, itemKey: Hash): number;
/**
 * Returns a code associated with the ped's item interaction, or minus one when unavailable.
 * @param ped Handle of the target ped.
 * @returns Signed 32-bit integer. Reads a signed field on a ped component.
 */
declare function GetPedItemInteractionMode(ped: Ped): number;
/**
 * Finds the last damaged bone. Check the result before using the bone ID.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns found (boolean) - True if the lookup succeeds. Read the separate output only for a successful lookup. ; outBone (Hash) - Bone ID, valid on success.
 */
declare function GetPedLastDamageBone(ped: Ped): [boolean, number];
/**
 * Returns the last hat object dropped by the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns Handle of the dropped hat object, or 0 when none resolves.
 */
declare function GetPedLastDroppedHat(ped: Ped): Entity;
/**
 * Returns a status code for the character's look-at request, including when there is no valid request.
 * @param ped Current ped handle.
 * @returns Returns a status code for the character's look-at request, including when there is no valid request.
 */
declare function GetPedLookAtRequestStatus(ped: Ped): number;
/**
 * Reads the ped's maximum health in whole health points. A ped that does not exist yields zero.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns Maximum health rounded toward zero, in health points.
 */
declare function GetPedMaxHealth(ped: Ped): number;
/**
 * Returns the ped's maximum stamina.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @returns The ped's maximum stamina.
 */
declare function GetPedMaxStamina(ped: Ped): number;
/**
 * Gives one of the models of a group of people.
 * @param populationSet A group of people who go together, by its name or its hash, for example 0xA06EFE5F, the crowd of the Mud Club.
 * @param modelIndex From 0 to GetNumModelsInPopulationSet minus one.
 * @returns The model, like GetHashKey: ready for CreatePed. 0 when the game has no such group.
 */
declare function GetPedModelNameInPopulationSet(populationSet: Hash, modelIndex: number): number | string;
/**
 * Returns the amount in the ped's money field, from 0 to 65535.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @returns The amount in the ped's money field, from 0 to 65535.
 */
declare function GetPedMoney(ped: Ped): number;
/**
 * Returns the ped's parachute state code.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @returns The ped's parachute state code.
 */
declare function GetPedParachuteState(ped: Ped): number;
/**
 * Returns a point offset horizontally from the pelvis. Zero offset gives its position when the bone exists.
 * @param ped Current ped handle.
 * @param pelvisOffset Signed horizontal offset along the projected local pelvis axis.
 * @returns Returns a point offset horizontally from the pelvis. Zero offset gives its position when the bone exists.
 */
declare function GetPedPelvisOffsetCoords(ped: Ped, pelvisOffset: number): Vector3;
/**
 * Reads the override for the character population budget. One means the normal calculation is used.
 * @returns Reads the override for the character population budget. One means the normal calculation is used.
 */
declare function GetPedPopulationBudgetScaleOverride(): number;
/**
 * Gets the primary weapon ID or a fallback ID.
 * @param ped Handle of the target ped. An observed input source supplies a ped.
 * @returns found (boolean) - Boolean. On failure it writes a fallback identifier and returns false. ; itemId (bytes[16]) - Four-word weapon ID or fallback value.
 */
declare function GetPedPrimaryWeaponItemId(ped: Ped): [boolean, string];
/**
 * Looks up a prop registered to the ped, optionally detaching it.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param propHash Identifier of the registered prop.
 * @param detachProp true requests the detach path. false only looks up the prop.
 * @returns Handle of the registered prop, or 0 if the lookup fails.
 */
declare function GetPedRegisterProp(ped: Ped, propHash: Hash, detachProp?: boolean): Entity;
/**
 * Returns the hash of the ped's default relationship group.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @returns The hash of the ped's default relationship group.
 */
declare function GetPedRelationshipGroupDefaultHash(ped: Ped): number;
/**
 * Returns the hash of the ped's current relationship group.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @returns The hash of the ped's current relationship group.
 */
declare function GetPedRelationshipGroupHash(ped: Ped): number;
/**
 * Reads the second volume reference for the selected ped defensive area. Returns zero if missing.
 * @param ped Current ped handle.
 * @param alternate Selects one of the two defensive areas assigned to the ped.
 * @returns Reads an identifier from one of two ped component records. The switch selects the alternate record.
 */
declare function GetPedSecondaryDefensiveVolume(ped: Ped, alternate: boolean): number;
/**
 * Reads the ped's sight range.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns Ped's sight range.
 */
declare function GetPedSeeingRange(ped: Ped): number;
/**
 * Returns the entity recorded as the source of the ped's death.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns Entity recorded as the cause of death, or 0 if no source is available.
 */
declare function GetPedSourceOfDeath(ped: Ped): Entity;
/**
 * Returns the ped's current stamina.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @returns The ped's current stamina.
 */
declare function GetPedStamina(ped: Ped): number;
/**
 * Reads the stored sweat value, or zero if unavailable.
 * @param ped Current ped handle.
 * @returns Reads the stored sweat value, or zero if unavailable.
 */
declare function GetPedSweat(ped: Ped): number;
/**
 * Returns the timestamp recorded for the ped's death.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @returns The timestamp recorded for the ped's death.
 */
declare function GetPedTimeOfDeath(ped: Ped): number;
/**
 * Reads the modifier for weapon damage dealt by this ped to the player.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns Modifier for weapon damage dealt by this ped to the player.
 */
declare function GetPedToPlayerWeaponDamageModifier(ped: Ped): number;
/**
 * Returns the ped's total armour across six body zones, in points.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @returns The ped's total armour across six body zones, in points.
 */
declare function GetPedTotalArmour(ped: Ped): number;
/**
 * Returns the ped using a scenario point, or an empty reference.
 * @param scenarioPoint Opaque reference returned by a scenario-point lookup. Keep the complete reference.
 * @returns The ped using a scenario point, or an empty reference.
 */
declare function GetPedUsingScenarioPoint(scenarioPoint: ScenarioPoint): Ped;
/**
 * Returns the ped's waypoint progress index.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @returns The ped's waypoint progress index.
 */
declare function GetPedWaypointProgress(ped: Ped): number;
/**
 * Computes a directional score from a ped, a target entity and a vector using normalized directions. Certain invalid states yield zero.
 * @param ped Ped whose component is accessed.
 * @param entity Entity to resolve.
 * @param position Three components. Their coordinate system and units are not confirmed yet.
 * @param checkState Boolean switch. Its effect is not confirmed yet.
 * @returns Single-precision number. Its unit is not confirmed yet.
 */
declare function GetPedWeaponAimScore(ped: Ped, entity: Entity, position: Place, checkState: boolean): number;
/**
 * Finds the inventory instance occupying an attachment point.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @param attachPoint Attachment index, 0 through 17. An empty slot has no weapon. Slot 0 is the primary slot.
 * @param alternate False reads the primary record at this slot. true selects its alternate record.
 * @returns found (boolean) - True when a complete instance identifier was written. ; outGuid (bytes[16]) - Instance ID as four 32-bit words.
 */
declare function GetPedWeaponGuidAtAttachPoint(ped: Ped, attachPoint: number, alternate: boolean): [boolean, string];
/**
 * Returns the ped's wetness amount using the higher of two stored levels.
 * @param ped Handle of the target ped.
 * @returns Single-precision number. Returns the larger of two floating-point values on the ped's component.
 */
declare function GetPedWetnessAmount(ped: Ped): number;
/**
 * Returns the ped taking the target's vehicle seat.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns Handle of the ped taking the seat, or 0 if there is none.
 */
declare function GetPedsJacker(ped: Ped): Ped;
/**
 * Returns coordinates from the first available persistent character record, or a zero vector if neither record is present.
 * @param character Persistent character reference to resolve.
 * @returns The result representation is not known yet.
 */
declare function GetPerscharCoords(character: Entity): Vector3;
/**
 * Builds a managed collection of keys associated with a persistent character. Their exact role is unknown.
 * @param characterHash Persistent character definition key.
 * @returns 64-bit result. Its meaning is not confirmed yet.
 */
declare function GetPerscharEntryKeys(characterHash: Hash): number | string;
/**
 * Reads the persistent character's stored heading in degrees. Returns zero when unavailable.
 * @param perschar Live persistent character handle.
 * @returns Reads the persistent character's stored heading in degrees. Returns zero when unavailable.
 */
declare function GetPerscharHeading(perschar: Entity): number;
/**
 * Finds the persistent-character record associated with a world ped.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @returns Persistent record handle, or 0 if no record is available.
 */
declare function GetPerscharIndexFromPedIndex(ped: Ped): Perschar;
/**
 * Returns the identity hash stored in the persistent-character record.
 * @param perschar Persistent-character record handle returned by a record lookup.
 * @returns The identity hash stored in the persistent-character record.
 */
declare function GetPerscharInfoHash(perschar: Perschar): number;
/**
 * Returns 2 when the count exceeds one, 0 when it is zero, and 1 otherwise, including when the persistent-character manager is unavailable.
 * @returns 0 for an empty manager, 2 for a count above one, and 1 otherwise.
 */
declare function GetPerscharManagerCountBand(): number;
/**
 * Looks up the 64-bit model identifier associated with a persistent-character definition.
 * @param characterHash Identity of a persistent-character definition. GetPerscharInfoHash reads it from a record.
 * @returns The hash of the character's model, like GetHashKey, or 0 when unavailable.
 */
declare function GetPerscharModelName(characterHash: Hash): number | string;
/**
 * Returns the outfit hash stored for the persistent story character.
 * @param characterHash Persistent story identity name or hash, such as "jason" or "lucia".
 * @returns The outfit hash stored for the persistent story character.
 */
declare function GetPerscharOutfit(characterHash: Hash): number;
/**
 * Resolves a persistent character back to its current world ped.
 * @param perschar Persistent-character record handle returned by a record lookup.
 * @returns World ped handle, or 0 if the character is not instantiated.
 */
declare function GetPerscharPedIndex(perschar: Perschar): Ped;
/**
 * Returns the position selected for a persistent character. Returns a zero vector if the lookup fails.
 * @param character Reference to the persistent character.
 * @param selector Selects the record to inspect.
 * @returns A 16-byte result. The current binding has no established result marker for this layout. Returns a 16-byte value from a persistent character's linked record using an additional selector.
 */
declare function GetPerscharPositionBySelector(character: Entity, selector: number): Vector3;
/**
 * Reads the code apparently used to group a persistent character's requests before building a mask.
 * @param characterKey Key used to look up the persistent character. 32-bit identifier for the lookup.
 * @param entryKey Lookup key of the entry. Unsigned integer input. Which values are valid is not known yet.
 * @returns Unsigned 32-bit result.
 */
declare function GetPerscharRequestGroupCode(characterKey: Hash, entryKey: number): number;
/**
 * Looks up the token for a persistent character entry. A missing entry yields the fallback value.
 * @param characterCode Code used to select the persistent-character entry.
 * @param entryCode Key of the entry in the selected collection.
 * @returns uint32 value.
 */
declare function GetPerscharRequestToken(characterCode: Hash, entryCode: number): number;
/**
 * Writes the tank capacity and current fuel quantity to two separate outputs. Their ratio is the fill fraction.
 * @param vehicle Live vehicle whose component or surface the operation accesses.
 * @returns capacityOut (number) - Tank capacity. ; levelOut (number) - Remaining fuel amount.
 */
declare function GetPetrolCapacityAndLevel(vehicle: Vehicle): [number, number];
/**
 * Returns the pickup's world object, or 0 if it cannot be resolved.
 * @param pickup Pickup record returned by creation. Its visible object can be retrieved separately.
 * @returns The pickup's world object, or 0 if it cannot be resolved.
 */
declare function GetPickupObject(pickup: Pickup): Prop;
/**
 * Returns the entity associated with a ready map pin, or 0 if unavailable.
 * @param pin Integer pin returned by PinMapEntity or PinClosestMapEntity. Keep it until release.
 * @returns The entity associated with a ready map pin, or 0 if unavailable.
 */
declare function GetPinnedMapEntity(pin: number): Entity;
/**
 * Returns the action ID at the given group index. Stale or out-of-range entries return zero.
 * @param groupId Player action group identifier.
 * @param entryIndex Zero-based index below the number of entries.
 * @returns integer value.
 */
declare function GetPlayerActionAtIndex(groupId: number, entryIndex: number): number;
/**
 * Looks up the control code for the player's action. Returns zero if the player lookup fails.
 * @param playerId Identifies the player whose state is accessed.
 * @returns A value of type integer.
 */
declare function GetPlayerActionControlId(playerId: number): number;
/**
 * Reads the normalized control value for an action. Returns zero when the control is missing.
 * @param actionId Player action ID.
 * @param actionControl Nonzero control key to look up in the action.
 * @returns Reads the normalized control value for an action. Returns zero when the control is missing.
 */
declare function GetPlayerActionControlNormal(actionId: number, actionControl: Hash): number;
/**
 * Returns the number of action entries in the group, or zero if the group is missing.
 * @param groupId Player action group identifier.
 * @returns An integer field from the resolved player action group.
 */
declare function GetPlayerActionCountInGroup(groupId: number): number;
/**
 * Looks up the action matching a key in a group. Returns zero if the group or key is missing.
 * @param groupId Player action group identifier.
 * @param entryCode Key of the entry in the selected collection.
 * @returns Integer from the matching entry, or zero if absent.
 */
declare function GetPlayerActionIdFromGroup(groupId: number, entryCode: number): number;
/**
 * Returns a name key based on the local player's discoveries, with a fallback for an unknown character.
 * @param nameModel Registered 64-bit character model.
 * @param outfitSelector Outfit variant key used for name lookup. Zero allows fallback to the model.
 * @param nameCharacter Persistent character hash to look up first, or zero.
 * @returns Returns a name key based on the local player's discoveries, with a fallback for an unknown character.
 */
declare function GetPlayerCharacterNameByDiscovery(nameModel: Hash, outfitSelector: Hash, nameCharacter: Hash): number;
/**
 * Finds the closest free-aim target and writes its reference.
 * @param player Local player index returned by GetPlayerIndex().
 * @returns found (boolean) - True if the lookup succeeds. Read the separate output only for a successful lookup. ; outEntity (Entity) - Entity selected by the query.
 */
declare function GetPlayerFreeAimClosestEntity(player: number): [boolean, Entity];
/**
 * Maps the local player's server ID back to a client index.
 * @param serverId The number of a player on the server.
 * @returns Their index here, or -1 when they are not in your world.
 */
declare function GetPlayerFromServerId(serverId: number): number;
/**
 * Finds the player of a state.
 * @param stateName The name of a state: 'player:3', 'entity:16777223' or 'global'.
 * @returns On the server, their number, or 0. On the client, their index, or -1 when they are not in your world.
 */
declare function GetPlayerFromStateBagName(stateName: string): number;
/**
 * Returns the local player index, 0 in single-player.
 * @returns The local player index, 0 in single-player.
 */
declare function GetPlayerIndex(): number;
/**
 * Returns what the player can interact with right now.
 * @param player Local player index returned by GetPlayerIndex().
 * @param targetOptionA Additional target a switch. What each state does is not known yet.
 * @param targetOptionB Additional target b switch. What each state does is not known yet.
 * @returns found (boolean) - True when the game found it. ; target (Entity) - The entity.
 */
declare function GetPlayerInteractionTargetEntity(player: number, targetOptionA?: boolean, targetOptionB?: boolean): [boolean, Entity];
/**
 * Gives the language a player chose in the launcher.
 * @param serverId On the server: the ID of the player, a decimal string works too. On the client: nothing, it is about this player.
 * @returns A short code: "en", "fr", "pt", "zh-Hans"... "en" when the player says nothing or is not there.
 */
declare function GetPlayerLanguage(serverId?: number | string): string;
/**
 * Reads the local player name on the client or a connected player name on the server.
 * @param player On the client, a player index, from GetActivePlayers(). On the server, their number, as a number or text.
 * @returns Name string, or nil if the player is unknown.
 */
declare function GetPlayerName(player: number | string): string | null;
/**
 * Looks up the local character by player index.
 * @param player On the client, a player index, from GetActivePlayers(), or -1 for you. On the server, the number of the player: source, or one of GetPlayers().
 * @returns The ped of that player, or 0 when they are not there.
 */
declare function GetPlayerPed(player: number): Ped;
/**
 * Looks up the ped controlled by the supplied player index.
 * @param player Only the low byte is read. 0 and 255 (also -1) resolve the local player. Other byte values yield an empty handle in this version. Seen in the game: 0, 255.
 * @returns Player ped handle, or 0 when the player cannot be found.
 */
declare function GetPlayerPed(player: number): Ped;
/**
 * Returns the persistent identity hash of the character controlled by the player.
 * @param player Local player index. GetPlayerIndex() returns 0 in single-player.
 * @returns The persistent identity hash of the character controlled by the player.
 */
declare function GetPlayerPerscharInfoHash(player: number): number;
/**
 * Returns the index of the player's radio station.
 * @returns The index of the player's radio station.
 */
declare function GetPlayerRadioStationIndex(): number;
/**
 * Returns the name hash of the player's selected radio station or zero if no station record is available.
 * @returns Returns the name hash of the player's selected radio station or zero if no station record is available.
 */
declare function GetPlayerRadioStationNameHash(): number;
/**
 * Maps a local player index to its server ID.
 * @param player A player index, from GetActivePlayers(). -1 is you.
 * @returns Their number on the server, or 0 when they are not in your world.
 */
declare function GetPlayerServerId(player: number): number;
/**
 * Writes the entity the player is targeting.
 * @param player Local player index returned by GetPlayerIndex().
 * @returns found (boolean) - True if the lookup succeeds. Read the separate output only for a successful lookup. ; outEntity (Entity) - Entity selected by the query.
 */
declare function GetPlayerTargetEntity(player: number): [boolean, Entity];
/**
 * Returns the wanted level of the player character, in stars.
 * @param playerPed Ped controlled by the player. Obtain it with PlayerPedId().
 * @returns The wanted level of the player character, in stars.
 */
declare function GetPlayerWantedLevel(playerPed: Ped): number;
/**
 * Returns the last vehicle associated with the player.
 * @returns Vehicle handle, or 0 if the player has no recorded vehicle.
 */
declare function GetPlayersLastVehicle(): Vehicle;
/**
 * Returns a key associated with the current speech of the ped, or zero if the component is missing.
 * @param ped Ped whose component is accessed.
 * @returns Unsigned 32-bit result.
 */
declare function GetPlayingSpeechForPed(ped: Ped): number;
/**
 * Returns a code for a selected population set model. The index must be below the model count.
 * @param populationSet Population set key.
 * @param index Zero-based model index.
 * @returns Signed 32-bit result.
 */
declare function GetPopulationSetEntryCode(populationSet: Hash, index: number): number;
/**
 * Finds a roadside point using a side selector and reports whether the search succeeded.
 * @param position World-space location as x, y and z in metres.
 * @param side Road side, -1, 0 or 1. The exact mapping is unknown.
 * @returns found (boolean) - True for a successful query. Consume the output fields only on success. ; positionOut (vector3) - Resulting world position.
 */
declare function GetPositionBySideOfRoad(position: Place, side: number): [boolean, Vector3];
/**
 * Writes six calendar and time components from the system clock. They are in universal time (UTC).
 * @returns year (integer) - System year. ; month (integer) - System month. ; day (integer) - Day of the month. ; hour (integer) - Hour component. ; minute (integer) - Minute component. ; second (integer) - Second component.
 */
declare function GetPosixTime(): [number, number, number, number, number, number];
/**
 * Returns the hash of the previous weather type.
 * @returns The hash of the previous weather type.
 */
declare function GetPrevWeatherTypeHashName(): number;
/**
 * Looks up an associated entity using a scenario point and a secondary key.
 * @param pointId Identifies the selected scenario point.
 * @param linkKey Key of the link to look up for this point.
 * @returns A value of type Entity.
 */
declare function GetPropForScenarioPoint(pointId: number | string, linkKey: number | string): Entity;
/**
 * Returns the information of a radio station.
 * @param stationKey Station name key.
 * @returns info (bytes[24]) - The information, as the game keeps it.
 */
declare function GetRadioStationInfoByName(stationKey: Hash): string;
/**
 * Returns the numeric name key for the selected radio station.
 * @param stationIndex Zero-based station index, compared with the station table size before lookup.
 * @returns The 32-bit station name key. A station without a name record can give zero.
 */
declare function GetRadioStationName(stationIndex: number): number;
/**
 * Reads the current rain level as a floating-point intensity.
 * @returns Current precipitation level as a real number. Absolute calibration is not confirmed yet.
 */
declare function GetRainLevel(): number;
/**
 * Searches for a random vehicle node within the radius and writes its position and ID.
 * @param position World-space location as x, y and z in metres.
 * @param radius Search or effect radius in metres, measured from the center.
 * @param optionA Unused slot. Keep the suggested value.
 * @param filter Selection filter. Exact effect unknown.
 * @param optionC Unused slot. Keep the suggested value.
 * @returns found (boolean) - True for a successful query. Consume the output fields only on success. ; positionOut (vector3) - Resulting world position. ; nodeOut (integer) - Node ID, zero on failure.
 */
declare function GetRandomVehicleNode(position: Place, radius: number, optionA?: boolean, filter?: boolean, optionC?: boolean): [boolean, Vector3, number];
/**
 * Looks for a random road node in the given radius, with a filter.
 * @param origin Origin supplied to the spatial operation. Three single-precision components. Units and coordinate frame are not known yet.
 * @param radius Spatial search radius. Single-precision input. Units and limits are not known yet.
 * @param filter Filter passed to the node search.
 * @returns found (boolean) - True when the game found it. ; position (vector3) - Where the node is. ; nodeId (integer) - Its number.
 */
declare function GetRandomVehicleNodeWithFilter(origin: Place, radius: number, filter: boolean): [boolean, Vector3, number];
/**
 * Picks a nonzero key using the weights of volume entries. Returns zero if no key is selected.
 * @param volumeId Volume containing weighted entries.
 * @returns Unsigned 32-bit result.
 */
declare function GetRandomWeightedVolumeEntryKey(volumeId: number): number;
/**
 * Returns the real-world clock value reported by the game.
 * @returns The real-world clock value reported by the game.
 */
declare function GetRealWorldTime(): number;
/**
 * Returns the relationship code from the first ped toward the second.
 * @param sourcePed Ped whose attitude is being measured.
 * @param targetPed Ped targeted by the first character.
 * @returns The relationship code from the first ped toward the second.
 */
declare function GetRelationshipBetweenPeds(sourcePed: Ped, targetPed: Ped): number;
/**
 * Looks up an integer relationship setting, including thresholds used to select a relationship state. A missing key yields zero.
 * @param statHash Relationship setting key. Score thresholds use 0x2948DE57 for stage 0, 0x8D39A637 for stage 1, 0x7B63028A for stage 2 and 0xF1ACEF1C for stage 3.
 * @returns Integer setting or threshold in relationship points, or zero for an unknown key.
 */
declare function GetRelationshipStatInt(statHash: Hash): number;
/**
 * Reads the protagonists' relationship state, normally 0-3. Zero is also the fallback when there is no record.
 * @returns Current relationship stage: 0 running on empty, 1 not so hot, 2 crazy in love, 3 hot together.
 */
declare function GetRelationshipState(): number;
/**
 * Reads the protagonists' relationship score in points. The result is an integer score converted to a number.
 * @returns Relationship score in points, or 0.0 if unavailable.
 */
declare function GetRelationshipValue(): number;
/**
 * Gives the height of a letter.
 * @param size The size given to SetTextScale.
 * @param font Read and ignored.
 * @returns The height, as a part of the screen.
 */
declare function GetRenderedCharacterHeight(size: number, font?: number): number;
/**
 * Gives the script camera that makes the picture, whoever created it.
 * @returns Its number, or -1 when the picture is the one of the game.
 */
declare function GetRenderingCam(): number;
/**
 * Looks up a resource at a zero-based index.
 * @param index Zero-based position in the requested list.
 * @returns Resource name, or nil for an invalid index.
 */
declare function GetResourceByFindIndex(index: number): string | null;
/**
 * Reads a stored floating-point value for this resource and side.
 * @param key Key name within the current store or metadata collection.
 * @returns Number or 0.0 for a missing key or another stored type.
 */
declare function GetResourceKvpFloat(key: string): number;
/**
 * Reads a stored integer for this resource and side.
 * @param key Key name within the current store or metadata collection.
 * @returns Integer or 0 for a missing key or another stored type.
 */
declare function GetResourceKvpInt(key: string): number;
/**
 * Reads a stored string for this resource and side.
 * @param key Key name within the current store or metadata collection.
 * @returns String or nil for a missing key or a different stored type.
 */
declare function GetResourceKvpString(key: string): string | null;
/**
 * Reads one manifest value for a metadata key.
 * @param resourceName Registered resource name, such as GetCurrentResourceName().
 * @param key Key name within the current store or metadata collection.
 * @param index Zero-based position in the requested list. Default is 0.
 * @returns Value string or nil if missing.
 */
declare function GetResourceMetadata(resourceName: string, key: string, index?: number): string | null;
/**
 * Looks up the base directory of a known resource.
 * @param resourceName Registered resource name, such as GetCurrentResourceName().
 * @returns Resource directory, or nil if unknown.
 */
declare function GetResourcePath(resourceName: string): string | null;
/**
 * Reads the current lifecycle state of a named resource.
 * @param resourceName Registered resource name, such as GetCurrentResourceName().
 * @returns One of starting, started, stopping, stopped or missing.
 */
declare function GetResourceState(resourceName: string): string;
/**
 * Returns the room name key associated with the entity.
 * @param entity Live world entity whose state is queried or changed.
 * @returns The numeric room key associated with this entity.
 */
declare function GetRoomKeyFromEntity(entity: Entity): number;
/**
 * Searches for a suitable pedestrian position and writes it on success.
 * @param position World-space location as x, y and z in metres.
 * @param pavementFilter Pedestrian placement filter. A pavement restriction is a candidate interpretation.
 * @param nodeFlags Bit mask selecting navigation options. The complete bit assignments are not confirmed yet.
 * @returns found (boolean) - True for a successful query. Consume the output fields only on success. ; positionOut (vector3) - Resulting world position.
 */
declare function GetSafeCoordForPed(position: Place, pavementFilter: boolean, nodeFlags: number): [boolean, Vector3];
/**
 * Returns the volume identifier attached to a valid scenario blocking area. An unavailable area or attachment yields -1.
 * @param blockingAreaId Identifier of a scenario blocking area.
 * @returns Attached volume identifier, or -1 on lookup failure.
 */
declare function GetScenarioBlockingAreaVolume(blockingAreaId: number): number;
/**
 * Returns the coordinates of a scenario point. A missing point gives the zero vector.
 * @param scenarioPoint Scenario point handle from a scenario search. Only the first 64-bit word is read.
 * @param positionOption Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @returns The coordinates of a scenario point. A missing point gives the zero vector.
 */
declare function GetScenarioPointCoords(scenarioPoint: Entity, positionOption?: boolean): Vector3;
/**
 * Returns the entity associated with the scenario point.
 * @param scenarioPoint Scenario point handle from a scenario search. Only the first 64-bit word is read.
 * @returns The entity associated with the scenario point.
 */
declare function GetScenarioPointEntity(scenarioPoint: Entity): Entity;
/**
 * Returns an entity link key if the point has one, otherwise zero.
 * @param pointId Identifies the selected scenario point.
 * @returns A value of type uint32.
 */
declare function GetScenarioPointEntityLinkId(pointId: number | string): number;
/**
 * Returns the heading of the scenario point.
 * @param scenarioPoint Scenario point handle from a scenario search. Only the first 64-bit word is read.
 * @param positionOption Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @returns The heading of the scenario point.
 */
declare function GetScenarioPointHeading(scenarioPoint: Entity, positionOption?: boolean): number;
/**
 * Returns the scenario point currently used by the ped, or an empty reference.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param scenarioFilter Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @returns The scenario point currently used by the ped, or an empty reference.
 */
declare function GetScenarioPointPedIsUsing(ped: Ped, scenarioFilter: boolean): ScenarioPoint;
/**
 * Returns the type code of the scenario point, or 0 if absent.
 * @param scenarioPoint 64-bit identifier of an existing scenario point.
 * @returns The type code of the scenario point, or 0 if absent.
 */
declare function GetScenarioPointType(scenarioPoint: number | string): number;
/**
 * Returns the scenario type code associated with the entity.
 * @param entity World entity to inspect or modify.
 * @returns The scenario type code associated with the entity.
 */
declare function GetScenarioPointTypePedIsUsing(entity: Entity): number;
/**
 * Projects a world point onto the screen and reports projection success.
 * @param position World position in metres, in x, y, z order.
 * @returns projected (boolean) - True on a successful screen projection. ; screenX (number) - From 0 at the left of the picture to 1 at the right. ; screenY (number) - From 0 at the top to 1 at the bottom.
 */
declare function GetScreenCoordFromWorldCoord(position: Place): [boolean, number, number];
/**
 * Writes the current render width and height in pixels.
 * @returns width (integer) - Width in pixels. ; height (integer) - Height in pixels.
 */
declare function GetScreenResolution(): [number, number];
/**
 * Returns the owning script identifier for a binding. A missing binding yields zero. Lookup may remove stale bindings.
 * @param bindingId Identifier of the binding to resolve. Unsigned integer input. Which values are valid is not known yet.
 * @returns Returns the owning script identifier for a binding.
 */
declare function GetScriptBindingOwner(bindingId: number): number;
/**
 * Resolves a code to a world reference in the current script context. The result is used in character queries.
 * @param lookupCode Key used in the lookup.
 * @returns World entity reference.
 */
declare function GetScriptEntityFromCode(lookupCode: number): Entity;
/**
 * Resolves an event record by key and updates the supplied value container from its data.
 * @param eventKey Identifier of the event to resolve. 32-bit identifier for the lookup.
 * @returns values (table) - The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.
 */
declare function GetScriptEventValues(eventKey: Hash): any;
/**
 * Returns a reference to a list of keys associated with the code in the current context.
 * @param key Lookup key for the selected registry. Its accepted keys are not known yet.
 * @returns A value of type int64.
 */
declare function GetScriptKeyListFromCode(key: Hash): number | string;
/**
 * Looks up the entity associated with an object key in the current context.
 * @param key Lookup key for the selected registry. Its accepted keys are not known yet.
 * @returns A structured 16-byte result.
 */
declare function GetScriptObjectFromCode(key: Hash): Entity;
/**
 * Looks up a pickup by code in the current context.
 * @param pickupCode Code of the pickup to look up.
 * @returns A structured 16-byte result.
 */
declare function GetScriptPickupFromCode(pickupCode: number): Entity;
/**
 * Returns the centre of a record's bounding sphere or a zero vector. The switch bypasses an additional record check.
 * @param recordId Identifier of the record to resolve.
 * @param bypassCheck True skips the additional check.
 * @returns Sphere centre, or the zero vector if the record or check fails.
 */
declare function GetScriptRecordBoundsCenter(recordId: number, bypassCheck: boolean): Vector3;
/**
 * Returns the number of counters defined for the record, or zero if its definition is missing.
 * @param recordId Script record ID.
 * @returns Returns the number of counters defined for the record, or zero if its definition is missing.
 */
declare function GetScriptRecordCounterCount(recordId: number): number;
/**
 * Reads one of four integer fields selected by codes 6, 8, 9 and 10 respectively.
 * @param recordId Identifier of the record to resolve.
 * @param selector Integer field to read. Use 6, 8, 9 or 10.
 * @returns One of four integer fields selected by codes 6, 8, 9 and 10 respectively.
 */
declare function GetScriptRecordIntBySelector(recordId: number, selector: number): number;
/**
 * Returns the number of points in the record, or zero if it is missing.
 * @param recordId Record ID.
 * @returns Returns the number of points in the record, or zero if it is missing.
 */
declare function GetScriptRecordPointCount(recordId: number): number;
/**
 * Looks up a record by key and returns its values.
 * @param key Lookup key for the selected registry. Its accepted keys are not known yet.
 * @returns values (int64) - The values of the record.
 */
declare function GetScriptRecordValues(key: number): number | string;
/**
 * Returns the action time of the selected task.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param taskIndex Numeric task code. Code 125 is treated as 126.
 * @returns The action time for a particular script task.
 */
declare function GetScriptTaskActionTime(ped: Ped, taskIndex: number): number;
/**
 * Returns the status code for the requested task, with 7 as a fallback.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param taskId Game task type to query. 0x15 selects the combat task.
 * @returns The status code for the requested task, with 7 as a fallback.
 */
declare function GetScriptTaskStatus(ped: Ped, taskId: number): number;
/**
 * Returns the shared time scale used during changes in game speed.
 * @returns Returns a shared floating-point time setting used during time-scale changes.
 */
declare function GetScriptTimeScale(): number;
/**
 * Measures elapsed script time within the current frame in microseconds.
 * @returns Elapsed microseconds since the frame's script timing origin.
 */
declare function GetScriptTimeWithinFrameInMicroseconds(): number;
/**
 * Looks up a volume by code in the current thread and returns its identifier.
 * @param volumeCode Volume code in the current context.
 * @returns Signed 32-bit integer. Updates thread-local script context during processing of a selected record and returns a signed result.
 */
declare function GetScriptVolumeFromCode(volumeCode: number): number;
/**
 * Returns the second ped associated with the line or a null handle if unavailable.
 * @param conversation Key of the current conversation.
 * @param lineIndex Zero-based line index.
 * @returns Returns the entity associated with a selected conversation entry. An unavailable entry yields a null reference.
 */
declare function GetScriptedConversationLineListener(conversation: Hash, lineIndex: number): Entity;
/**
 * Returns the ped who speaks the specified conversation line.
 * @param conversation Current conversation key.
 * @param lineIndex Line index to resolve to a speaker.
 * @returns Entity reference.
 */
declare function GetScriptedConversationLineSpeaker(conversation: Hash, lineIndex: number): Entity;
/**
 * Returns a status derived from the conversation state and a record option. A missing conversation returns zero.
 * @param conversation Conversation key.
 * @returns Unsigned 32-bit result.
 */
declare function GetScriptedConversationPlaybackStatus(conversation: Hash): number;
/**
 * Returns the conversation state code. This code affects whether the current line is available.
 * @param conversation Conversation key to check.
 * @returns Signed 32-bit integer. Returns a signed property for a record looked up by identifier.
 */
declare function GetScriptedConversationState(conversation: Hash): number;
/**
 * Returns the position of a registered cover point.
 * @param coverId ID of an existing cover point.
 * @returns The position of a scripted cover point.
 */
declare function GetScriptedCoverPointCoords(coverId: number): Vector3;
/**
 * Returns the vehicle seat the ped is trying to enter.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns Target seat index, or -3 when unavailable.
 */
declare function GetSeatPedIsTryingToEnter(ped: Ped): number;
/**
 * Returns the seat occupied by a ped. The driver uses -1, the first passenger uses 0, and the no-vehicle path returns -3.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns Occupied seat index, or -3 on the no-vehicle path.
 */
declare function GetSeatPedIsUsing(ped: Ped): number;
/**
 * Returns the seconds component, 0 through 59, of a nonnegative timestamp counted in seconds from 1 January 1970.
 * @param timestamp Whole seconds since 1 January 1970. Calendar component queries are established for nonnegative values.
 * @returns Signed 32-bit integer. Returns the seconds component, 0 through 59, of a nonnegative timestamp counted in seconds from 1 January 1970.
 */
declare function GetSecondsFromTimestamp(timestamp: number): number;
/**
 * Converts the in-game calendar date and time to an elapsed-second count.
 * @returns Signed number of in-game seconds relative to the base year 1970.
 */
declare function GetSecondsSinceBaseYear(): number;
/**
 * Returns the ped's progress index within a task sequence.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @returns The ped's progress index within a task sequence.
 */
declare function GetSequenceProgress(ped: Ped): number;
/**
 * Counts recorded tasks in a sequence. Returns -1 for an invalid sequence.
 * @param sequenceId Task sequence handle.
 * @returns Counts recorded tasks in a sequence. Returns -1 for an invalid sequence.
 */
declare function GetSequenceTaskCount(sequenceId: number): number;
/**
 * Reads the server tick from the current network time sample.
 * @returns Server tick number, or nil before synchronization.
 */
declare function GetServerTick(): number | null;
/**
 * Polls a shape test and fills the hit outputs when its result is ready.
 * @param testHandle Handle returned by a shape-test creation call. Poll it while pending.
 * @param filterHit Restrict the reported entity by class. The hit is still reported.
 * @returns status (uint32) - Unsigned status code, 0 invalid, 1 pending, 2 completed. ; hit (integer) - 1 for a hit, 0 for a miss. Wait for status 2. ; point (vector3) - Impact position when hit is 1. ; normal (vector3) - Surface normal when hit is 1. ; entityHit (Entity) - The vehicle, person or object hit; 0 for the world.
 */
declare function GetShapeTestResult(testHandle: number, filterHit?: boolean): [number, number, Vector3, Vector3, Entity];
/**
 * Reads the result of a shape test, with the material that was hit: road, grass, wood...
 * @param testHandle The number given by the function that started the test.
 * @returns result (uint32) - 2 when the test is over: read the rest only then. ; hitFlag (integer) - 1 when something was hit. ; hitOut (vector3) - The point hit. ; normalOut (vector3) - The direction of the surface. ; materialOut (Hash) - The hash of the material: materials.md has the 199 of them, for example "ROAD_TARMAC". ; entityHit (Entity) - The entity hit, or 0.
 */
declare function GetShapeTestResultIncludingMaterial(testHandle: number): [number, number, Vector3, Vector3, number, Entity];
/**
 * Reads the current snow level.
 * @returns Current precipitation level as a real number. Absolute calibration is not confirmed yet.
 */
declare function GetSnowLevel(): number;
/**
 * Writes a spawn position and heading associated with a road node.
 * @param nodeId Vehicle navigation node identifier returned by a node lookup.
 * @param referencePoint World-space location as x, y and z in metres.
 * @returns positionOut (vector3) - Resulting world position. ; headingOut (number) - Heading at the selected point.
 */
declare function GetSpawnDataForRoadNode(nodeId: number, referencePoint: Place): [Vector3, number];
/**
 * Reads the ped's stamina depletion multiplier.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns Ped's stamina depletion multiplier.
 */
declare function GetStaminaDepletionMultiplier(ped: Ped): number;
/**
 * Reads the ped's stamina recovery multiplier.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns Ped's stamina recovery multiplier.
 */
declare function GetStaminaRechargeMultiplier(ped: Ped): number;
/**
 * Lists the keys of a state.
 * @param stateName The name of a state: 'player:3', 'entity:16777223' or 'global'.
 * @returns The keys, sorted.
 */
declare function GetStateBagKeys(stateName: string): string[];
/**
 * Reads a value of a state by its name.
 * @param stateName The name of a state: 'player:3', 'entity:16777223' or 'global'.
 * @param key The key.
 * @returns The value, or nil.
 */
declare function GetStateBagValue(stateName: string, key: string): any;
/**
 * Reads the status of the sorted photo-list operation.
 * @returns Operation status code. The value 1 occurs during the operation check. The full state enumeration is not confirmed yet.
 */
declare function GetStatusOfSortedListOperation(): number;
/**
 * Reads the status of a high-quality photo capture request.
 * @returns Operation status code. The value 1 occurs during the operation check. The full state enumeration is not confirmed yet.
 */
declare function GetStatusOfTakeHighQualityPhoto(): number;
/**
 * Writes name keys for the street and the crossing road near the given point.
 * @param position World-space location as x, y and z in metres.
 * @param streetKey Initial street key. Use zero.
 * @returns streetKey (Hash) - Street name key. ; crossingKey (Hash) - Name key of a second distinct street, if present.
 */
declare function GetStreetNameAtCoord(position: Place, streetKey?: Hash): [number, number];
/**
 * Gives the name of a street: Peach Palm Drive, Ocean Sound Road...
 * @param street A key from GetStreetNameAtCoord.
 * @returns The name, in the language of the player, or an empty text.
 */
declare function GetStreetNameFromHashKey(street: Hash): string;
/**
 * Reads the system timer which can advance while updates to the simulation clock are skipped.
 * @returns Signed timer value in milliseconds.
 */
declare function GetSystemTime(): number;
/**
 * Returns the current system time step.
 * @returns The current system time step.
 */
declare function GetSystemTimeStep(): number;
/**
 * Lists those heard right now, yourself included: for a list of the voices on the radio, for example.
 * @returns players (table[]) - One table per voice: `serverId`, `level` (0 to 1), `near`, `radio` and `call` (how it is heard).
 */
declare function GetTalkingPlayers(): any[];
/**
 * Returns the target frame rate in whole frames per second from the configured interval.
 * @returns The target frame rate, in whole frames per second.
 */
declare function GetTargetFrameRate(): number;
/**
 * Checks whether the ped's combat task is ready to fire.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @returns true if the ped's combat task is ready to fire, otherwise false.
 */
declare function GetTaskCombatReadyToShoot(ped: Ped): boolean;
/**
 * Reads a protagonist's temper condition. Zero is the ordinary condition and also the fallback for a missing record.
 * @param characterHash Protagonist name or hash. Use "jason" (0x257E5BAC) or "lucia" (0x2FE5AF54).
 * @returns Condition code: 0 for ordinary, 1 and 2 for distressed variants, 3 for irredeemable.
 */
declare function GetTemperCondition(characterHash: Hash): number;
/**
 * Converts the protagonist's temper score to a level. Known levels include 2, 4, 5 and 7. A missing character record yields 6.
 * @param characterHash Protagonist name or hash. Use "jason" (0x257E5BAC) or "lucia" (0x2FE5AF54).
 * @returns Temper level. Known levels are 2 (psycho), 4 (violent), 5 (hardened) and 7 (professional). A missing character yields 6.
 */
declare function GetTemperLevel(characterHash: Hash): number;
/**
 * Reads the protagonist's raw temper score, including negative values. Returns zero if the record is missing.
 * @param characterHash Protagonist name or hash. Use "jason" (0x257E5BAC) or "lucia" (0x2FE5AF54).
 * @returns Raw temper score, or zero if unavailable.
 */
declare function GetTemperValue(characterHash: Hash): number;
/**
 * Computes endTime minus startTime as a signed 32-bit difference, including clock wraparound. Works in single-player.
 * @param startTime Starting reading of a 32-bit clock. The local network clock measures milliseconds of game time.
 * @param endTime Ending reading of the same clock, in the same units as startTime.
 * @returns Signed difference in milliseconds for readings from either network clock.
 */
declare function GetTimeDifference(startTime: number, endTime: number): number;
/**
 * Returns the settings the game uses as time limits.
 * @returns done (boolean) - Always true. ; settings (bytes[24]) - The settings, whose units are unknown.
 */
declare function GetTimeLimitSettings(): [boolean, string];
/**
 * Reads the elapsed time since law officers last saw the player in the selected incident. Missing incident data yields zero.
 * @param playerPed Current player character, normally PlayerPedId().
 * @param incidentKey Law incident lookup key for this player. Zero selects the current entry.
 * @param includeFiltered True also accepts an incident normally excluded by the status filter. False applies the filter.
 * @returns Elapsed time, or 0.0 if unavailable. Its unit is not confirmed yet.
 */
declare function GetTimeSinceLastSeenByLaw(playerPed: Ped, incidentKey: number, includeFiltered?: boolean): number;
/**
 * Returns the index of the active screen filter (a "timecycle modifier").
 * @returns The index of the active screen filter.
 */
declare function GetTimecycleModifierIndex(): number;
/**
 * Reads the ped's total damage value attributed to AI.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns Ped's total damage value attributed to AI.
 */
declare function GetTotalPedDamageFromAi(ped: Ped): number;
/**
 * Returns the last vehicle in the train by following the links from the supplied vehicle. If it is already last, it is returned.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @returns The associated train car reference.
 */
declare function GetTrainCar(vehicle: Vehicle): Vehicle;
/**
 * Returns the requested carriage of the train.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param carriageIndex Index of the car within the train or configuration. Seen in the game: 1.
 * @returns The requested carriage of the train.
 */
declare function GetTrainCarriage(vehicle: Vehicle, carriageIndex: number): Vehicle;
/**
 * Returns the number of vehicles in the train, including the first one. Returns zero if no compatible train is found.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @returns The number of vehicles in the train, the first one included; 0 when there is no such train.
 */
declare function GetTrainCarriageTrailerNumber(vehicle: Vehicle): number;
/**
 * Returns the model identifier at a position in the train configuration.
 * @param configHash 32-bit configuration identifier.
 * @param carriageIndex Index of the car within the train or configuration.
 * @returns The hash of the model at that position in the train, like GetHashKey.
 */
declare function GetTrainModelFromTrainConfigByCarIndex(configHash: Hash, carriageIndex: number): number | string;
/**
 * Reads a transport configuration bit. False is also returned for an invalid index or an unavailable transport.
 * @param transport Live transport entity whose seats or configuration are being used.
 * @param configFlag The setting of the vehicle, by its number, from 0 to 96: numbers.md says what those we know do, for example 27 (the player cannot get in).
 * @returns True when the selected bit is set.
 */
declare function GetTransportConfigFlag(transport: Entity, configFlag: number): boolean;
/**
 * Returns the number of seconds since the Unix epoch.
 * @returns The number of seconds since the Unix epoch.
 */
declare function GetUnixTimeSeconds(): number;
/**
 * Returns the slot position, the group position if the slot is missing, or the area origin if the group is missing. An invalid area returns zero.
 * @param areaSlot Zero-based zone index below the loaded zone count.
 * @param areaGroupOrDefault Group index. -1 falls back to the zone.
 * @param areaPointOrDefault Point index. -1 falls back to the group.
 * @returns Returns the slot position, the group position if the slot is missing, or the area origin if the group is missing. An invalid area returns zero.
 */
declare function GetVehicleAreaSlotCoords(areaSlot: number, areaGroupOrDefault: number, areaPointOrDefault: number): Vector3;
/**
 * Returns a slot direction or a group direction when the slot is missing. An invalid area or group returns zero.
 * @param areaSlot Zero-based zone index below the loaded zone count.
 * @param areaGroup Zero-based group index in the zone.
 * @param areaPointOrDefault Point index. -1 falls back to the group.
 * @returns Returns a slot direction or a group direction when the slot is missing. An invalid area or group returns zero.
 */
declare function GetVehicleAreaSlotDirection(areaSlot: number, areaGroup: number, areaPointOrDefault: number): Vector3;
/**
 * Returns the entity linked to the first matching joint or a null reference.
 * @param vehicle Vehicle to inspect or change.
 * @returns Returns the entity linked to the first matching joint or a null reference.
 */
declare function GetVehicleArticulationEntity(vehicle: Vehicle): Entity;
/**
 * Returns the number of eligible vehicle seats under the selected occupancy rule.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param includeOccupied true includes eligible occupied seats, false counts only eligible free seats.
 * @returns The number of eligible vehicle seats under the selected occupancy rule.
 */
declare function GetVehicleAvailableSeatCount(vehicle: Vehicle, includeOccupied: boolean): number;
/**
 * Returns the vehicle's body health on the body damage scale.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @returns The vehicle's body health on the body damage scale.
 */
declare function GetVehicleBodyHealth(vehicle: Vehicle): number;
/**
 * Returns a cached vehicle factor used in body-health calculations. A dirty cache is recomputed from weighted component values.
 * @param vehicle Handle of the target vehicle.
 * @returns Returns a cached vehicle factor used in body-health calculations.
 */
declare function GetVehicleBodyHealthFactor(vehicle: Vehicle): number;
/**
 * Returns the total number of carrier slots, including occupied slots.
 * @param carrier Carrier vehicle equipped for this link.
 * @returns Returns the total number of carrier slots, including occupied slots.
 */
declare function GetVehicleCarrierSlotCount(carrier: Entity): number;
/**
 * Gives the size of a vehicle: its two opposite corners in its own axes, x to the right, y to the front, z up.
 * @param vehicle Vehicle to inspect or change.
 * @returns minimum (vector3) - The rear left bottom corner, from the centre of the vehicle. ; maximum (vector3) - The front right top corner, from the centre of the vehicle.
 */
declare function GetVehicleDimensions(vehicle: Vehicle): [Vector3, Vector3];
/**
 * Tells how dirty a vehicle is.
 * @param vehicle The vehicle.
 * @returns From 0 (clean) to 1, as SetVehicleDirtLevel takes it.
 */
declare function GetVehicleDirtLevel(vehicle: Vehicle): number;
/**
 * Returns the fraction of the door opening, from 0 closed to 1 fully open.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param doorIndex Door fitted on this model. Index 0 is the front left door. Indices 0-5 are commonly used.
 * @returns The fraction of the door opening, from 0 closed to 1 fully open.
 */
declare function GetVehicleDoorAngleRatio(vehicle: Vehicle, doorIndex: number): number;
/**
 * Returns the door lock state code for the vehicle.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @returns The door lock state code for the vehicle.
 */
declare function GetVehicleDoorLockStatus(vehicle: Vehicle): number;
/**
 * Returns the engine condition on a scale of 0 to 1, with 1 for a new engine.
 * @param vehicle Check that the vehicle exists before reading engine health.
 * @returns The health of the engine, from 0 to 1. Also 1 when the vehicle does not exist; 2 is possible when there is nothing to measure.
 */
declare function GetVehicleEngineHealth(vehicle: Vehicle): number;
/**
 * Reads how fast a vehicle's engine turns.
 * @param vehicle Vehicle to read.
 * @returns The engine speed, in revolutions per minute; 0 with the engine off.
 */
declare function GetVehicleEngineRpm(vehicle: Vehicle): number;
/**
 * Returns the estimated maximum speed of the vehicle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @returns The estimated maximum speed of the vehicle.
 */
declare function GetVehicleEstimatedMaxSpeed(vehicle: Vehicle): number;
/**
 * Returns the vehicle's exterior dirt level. The setting ranges from 0 to 1.
 * @param vehicle Vehicle to inspect or change.
 * @returns Returns the vehicle's exterior dirt level. The setting ranges from 0 to 1.
 */
declare function GetVehicleExteriorDirtLevel(vehicle: Vehicle): number;
/**
 * Resolves an indexed item to a vehicle reference.
 * @param item Script item index. Use an item obtained from an indexed item query.
 * @returns A world entity handle for the indexed item, or a null reference when there is none.
 */
declare function GetVehicleFromIndexedItem(item: number): Entity;
/**
 * Returns the lock status of this door, or zero if it cannot be found.
 * @param vehicle Vehicle to inspect or change.
 * @param doorIndex Door ID supported by this vehicle.
 * @returns Returns the lock status of this door, or zero if it cannot be found.
 */
declare function GetVehicleIndividualDoorLockStatus(vehicle: Vehicle, doorIndex: number): number;
/**
 * Lists the parts a vehicle has now.
 * @param vehicle The vehicle, whose parts can be changed (IsVehicleModdable).
 * @returns mods (table) - The keys of the parts.
 */
declare function GetVehicleInstalledMods(vehicle: Vehicle): any;
/**
 * Returns the vehicle inventory identifier, or -1 when the vehicle has no resolved inventory.
 * @param vehicle Handle of the target vehicle.
 * @returns Signed 32-bit integer. Returns the vehicle inventory identifier, or -1 when the vehicle has no resolved inventory.
 */
declare function GetVehicleInventoryId(vehicle: Vehicle): number;
/**
 * Returns an entity linked to the vehicle.
 * @param vehicle Vehicle whose component is accessed.
 * @returns found (boolean) - True when the game found it. ; linkedEntity (Entity) - The entity.
 */
declare function GetVehicleLinkedEntity(vehicle: Vehicle): [boolean, Entity];
/**
 * Returns the number of passenger seats, excluding the driver.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @returns The number of passenger seats, excluding the driver.
 */
declare function GetVehicleMaxNumberOfPassengers(vehicle: Vehicle): number;
/**
 * Returns the part a vehicle has in a category.
 * @param vehicle Number of the vehicle.
 * @param category Category of the part, by its name: rims, livery, bonnet, boot, bumper_f, bumper_r, exhaust, engine, brakes, paint1_colour, light_tint_front...
 * @returns Key of the part, 0 when there is none in this category, -1 when the vehicle does not exist.
 */
declare function GetVehicleMod(vehicle: Vehicle, category: Hash): number;
/**
 * Lists the categories of parts that a vehicle can receive: bumpers, rims, paints, tints...
 * @param vehicle The vehicle, whose parts can be changed (IsVehicleModdable).
 * @returns categories (Hash[]) - The keys of the categories, sorted by nothing in particular.
 */
declare function GetVehicleModCategories(vehicle: Vehicle): number[];
/**
 * Returns the category of a part, the one GetVehicleMod takes.
 * @param mod The part: its name, for example rim_street_003, or its key, as GetVehicleMod returns it.
 * @returns Category of the part, -1 when the key is unknown.
 */
declare function GetVehicleModCategory(mod: Hash): number;
/**
 * Collects codes associated with a vehicle modification key.
 * @param itemKey Key used to look up the item definition.
 * @returns output (table) - The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.
 */
declare function GetVehicleModCodes(itemKey: Hash): any;
/**
 * Gives the colour of a paint.
 * @param modHash The key of a paint.
 * @returns result (boolean) - true when the part is a paint ; redOut (uint32) - Red, from 0 to 255 ; greenOut (uint32) - Green ; blueOut (uint32) - Blue
 */
declare function GetVehicleModColorComponents(modHash: Hash): [boolean, number, number, number];
/**
 * Copies the vehicle modification entries for the given key and checks whether the collection contains any items.
 * @param recordKey Key used to look up the record. Unsigned integer input. Which values are valid is not known yet.
 * @returns any (boolean) - True when the list is not empty. ; list (table) - The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.
 */
declare function GetVehicleModEntriesByKey(recordKey: number): [boolean, any];
/**
 * Retrieves two collections for a vehicle modification. Returns true if either collection contains data.
 * @param vehicle Vehicle whose component is accessed.
 * @param modKey Key in the vehicle modification registry.
 * @returns any (boolean) - True when either collection holds something. ; first (int64) - The first collection. ; second (int64) - The second one.
 */
declare function GetVehicleModEntryCollections(vehicle: Vehicle, modKey: number): [boolean, number | string, number | string];
/**
 * Gives the shop item of a part, which carries its name.
 * @param mod The key of the part.
 * @returns The key of the item, 0 when the part has none, -1 when the part does not exist.
 */
declare function GetVehicleModItem(mod: number): number;
/**
 * Returns the kit of a vehicle: the base that decides which parts it can take.
 * @param vehicle Number of the vehicle.
 * @returns Key of the kit, 0 when the vehicle has none.
 */
declare function GetVehicleModKit(vehicle: Vehicle): number;
/**
 * Lists the codes attached to a mod kit. What each code means is still unknown: these are not the modifications of the kit.
 * @param itemKey The mod kit, from GetVehicleModKit.
 * @returns output (table) - The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.
 */
declare function GetVehicleModKitCodes(itemKey: Hash): any;
/**
 * Gives the number of seats of a vehicle model.
 * @param modelId Model name, or its hash (GetHashKey).
 * @returns The number of seats, the driver included; 0 for a model that is not loaded, or not a vehicle.
 */
declare function GetVehicleModelNumberOfSeats(modelId: Hash): number;
/**
 * Returns 1 for a car, quad or two-wheeler, 4 for a boat and 0 for other models.
 * @param modelId Full vehicle model identifier.
 * @returns Returns 1 for a car, quad or two-wheeler, 4 for a boat and 0 for other models.
 */
declare function GetVehicleModelRoadOrWaterMask(modelId: Hash): number;
/**
 * Lists the parts of a category that fit a vehicle.
 * @param vehicle The vehicle, whose parts can be changed (IsVehicleModdable).
 * @param category The category, by its name, for example paint1_colour or rims, or by its key.
 * @returns mods (Hash[]) - The keys of the parts. Empty when the vehicle has none in this category.
 */
declare function GetVehicleModsByCategory(vehicle: Vehicle, category: Hash): number[];
/**
 * Returns the entity on the selected mount or an empty handle.
 * @param carrier Carrier vehicle equipped for this link.
 * @param mountIndex Zero-based mount index. -1 searches for the first occupied one.
 * @returns Returns the entity on the selected mount or an empty handle.
 */
declare function GetVehicleMountOccupant(carrier: Entity, mountIndex: number): Entity;
/**
 * Returns the vehicle's mud level. The setting ranges from 0 to 1.
 * @param vehicle Vehicle to inspect or change.
 * @returns Returns the vehicle's mud level. The setting ranges from 0 to 1.
 */
declare function GetVehicleMudLevel(vehicle: Vehicle): number;
/**
 * Reads the class of a road node. The meaning of each class is not confirmed yet.
 * @param nodeId Valid vehicle node ID.
 * @returns found (boolean) - True when the game found it. ; nodeClass (uint32) - The class of the node, whose meaning is not confirmed yet.
 */
declare function GetVehicleNodeClass(nodeId: number): [boolean, number];
/**
 * Writes the vehicle navigation node's world position to the destination vector.
 * @param nodeId Vehicle navigation node identifier returned by a node lookup.
 * @returns positionOut (vector3) - Resulting world position.
 */
declare function GetVehicleNodePosition(nodeId: number): Vector3;
/**
 * Returns the vehicle's current passenger count.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @returns The vehicle's current passenger count.
 */
declare function GetVehicleNumberOfPassengers(vehicle: Vehicle): number;
/**
 * Reads the plate of a vehicle.
 * @param vehicle The vehicle.
 * @returns The plate, without the spaces around it.
 */
declare function GetVehicleNumberPlateText(vehicle: Vehicle): string;
/**
 * Returns damage for the named vehicle part group. A missing vehicle or component yields zero. For the engine group this is the complement of engine health.
 * @param vehicle Vehicle whose component is accessed.
 * @param partGroupHash 32-bit name hash. Seen in the game: Windows (0xBF7DCC43), 1970334199.
 * @returns Single-precision number. Its unit is not confirmed yet.
 */
declare function GetVehiclePartGroupDamage(vehicle: Vehicle, partGroupHash: Hash): number;
/**
 * Collects vehicle part-group data into a managed output for the supplied part-group hash.
 * @param vehicle Vehicle whose component is accessed.
 * @param partGroupHash 32-bit name hash.
 * @returns any (boolean) - True when the list is not empty. ; list (table) - The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.
 */
declare function GetVehiclePartGroupDamageEntries(vehicle: Vehicle, partGroupHash: Hash): [boolean, any];
/**
 * Looks up the vehicle the ped is entering. Returns zero when there is no target.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param targetFilter Switch passed to the entering-vehicle lookup. Both states occur. Its exact target distinction is not confirmed yet. Seen in the game: false, true.
 * @returns Handle of the vehicle the ped is trying to enter, or 0 when unavailable.
 */
declare function GetVehiclePedIsEntering(ped: Ped, targetFilter: boolean): Vehicle;
/**
 * Returns the vehicle occupied by the ped or found through its transport task, or 0 on foot without a target.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param includeTarget true also searches the ped's transport task target if it has no current vehicle. Default is false.
 * @returns The vehicle occupied by the ped or found through its transport task, or 0 on foot without a target.
 */
declare function GetVehiclePedIsUsing(ped: Ped, includeTarget?: boolean): Vehicle;
/**
 * Returns the health of the fuel tank.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @returns The health of the fuel tank.
 */
declare function GetVehiclePetrolTankHealth(vehicle: Vehicle): number;
/**
 * Returns the index of the vehicle's primary seat.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @returns The index of the vehicle's primary seat.
 */
declare function GetVehiclePrimarySeatIndex(vehicle: Vehicle): number;
/**
 * Returns the prop-set reference in the selected vehicle slot, or 0 if empty.
 * @param vehicle Handle of the vehicle that owns the prop-set slots.
 * @param propSetSlot Vehicle prop-set slot from 0 through 7. Supply a nonnegative index.
 * @returns The prop-set reference in the selected vehicle slot, or 0 if empty.
 */
declare function GetVehiclePropSet(vehicle: Vehicle, propSetSlot: number): PropSet;
/**
 * Returns the capacity of eight prop set slots if the vehicle has the component, otherwise zero.
 * @param vehicle Available vehicle or null handle.
 * @returns Returns the capacity of eight prop set slots if the vehicle has the component, otherwise zero.
 */
declare function GetVehiclePropSetSlotCount(vehicle: Vehicle): number;
/**
 * Returns the vehicle's radio station index. Returns 255 for an inactive radio or an unlisted station and minus one on lookup failure.
 * @param vehicle Existing vehicle.
 * @returns Returns the vehicle's radio station index. Returns 255 for an inactive radio or an unlisted station and minus one on lookup failure.
 */
declare function GetVehicleRadioStationIndex(vehicle: Vehicle): number;
/**
 * Reads the status of a vehicle task. Returns seven if the task or vehicle cannot be found.
 * @param vehicle Vehicle whose component is accessed.
 * @param taskId Vehicle task code to monitor.
 * @returns Unsigned 32-bit result.
 */
declare function GetVehicleScriptTaskStatus(vehicle: Vehicle, taskId: number): number;
/**
 * Computes the position for the ped to enter a vehicle seat.
 * @param ped Ped whose component is accessed.
 * @param vehicle Vehicle containing the seat.
 * @param seatIndex Seat index, minus one for the driver.
 * @returns The return representation is not known yet.
 */
declare function GetVehicleSeatEntryPositionForPed(ped: Ped, vehicle: Vehicle, seatIndex: number): Vector3;
/**
 * Reads the steering input setting. Returns zero if it is absent.
 * @param vehicle Vehicle to inspect or change.
 * @returns Reads the steering input setting. Returns zero if it is absent.
 */
declare function GetVehicleSteerBias(vehicle: Vehicle): number;
/**
 * Writes the trailer attached to the towing vehicle and reports whether it was found.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @returns found (boolean) - True if the vehicle has a trailer. ; trailerOut (Entity) - Trailer attached to the vehicle.
 */
declare function GetVehicleTrailerVehicle(vehicle: Vehicle): [boolean, Entity];
/**
 * Looks up a vehicle type definition by its 64-bit identifier and updates the caller's managed result.
 * @param vehicleTypeId Long vehicle type identifier.
 * @returns result (table) - The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.
 */
declare function GetVehicleTypeTags(vehicleTypeId: number | string): any;
/**
 * Checks whether the vehicle's tyres can burst.
 * @param vehicle Vehicle to inspect or change.
 * @returns Checks whether the vehicle's tyres can burst.
 */
declare function GetVehicleTyresCanBurst(vehicle: Vehicle): boolean;
/**
 * Returns the vehicle's progress index during waypoint playback.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @returns The vehicle's progress index during waypoint playback.
 */
declare function GetVehicleWaypointProgress(vehicle: Vehicle): number;
/**
 * Returns the vehicle's current target waypoint index.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @returns The vehicle's current target waypoint index.
 */
declare function GetVehicleWaypointTargetPoint(vehicle: Vehicle): number;
/**
 * Fills a collection of keys based on the seat occupied by the ped in the vehicle.
 * @param vehicle Vehicle whose component is accessed.
 * @param ped Ped whose component is accessed.
 * @returns any (boolean) - True when the list is not empty. ; list (table) - The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.
 */
declare function GetVehicleWeaponsForPed(vehicle: Vehicle, ped: Ped): [boolean, any];
/**
 * Checks whether the vehicle's wheels can break. Returns false if the vehicle or component is missing.
 * @param vehicleLive Valid loaded vehicle.
 * @returns Checks whether the vehicle's wheels can break. Returns false if the vehicle or component is missing.
 */
declare function GetVehicleWheelsCanBreak(vehicleLive: Vehicle): boolean;
/**
 * Tells where the voice chat of this player is: for an indicator of your own.
 * @returns state (table?) - nil without voice chat; otherwise `open` (a key of the voice chat is held), `radio` (the one of the radio), `reach`, `metres`, and `microphone`: `running`, `opening`, `resting` (closed until they talk), `forbidden` (Windows forbids it) or `missing`.
 */
declare function GetVoiceState(): any | null;
/**
 * Writes the two opposite corners of the volume's bounding box.
 * @param volume Handle of a world volume, as returned by a volume creation call.
 * @returns lower (vector3) - First corner in world space. ; upper (vector3) - Opposite corner in world space.
 */
declare function GetVolumeBounds(volume: number): [Vector3, Vector3];
/**
 * Returns the volume's world position. A failed lookup yields a zero vector.
 * @param volume Handle of a world volume, as returned by a volume creation call.
 * @returns A three-component position in world coordinates.
 */
declare function GetVolumeCoords(volume: number): Vector3;
/**
 * Returns the short ID associated with a volume lock request, or zero if missing.
 * @param requestId Volume lock request ID.
 * @returns Unsigned integer. Returns an unsigned property for an identifier used in volume-lock requests.
 */
declare function GetVolumeLockIdFromRequest(requestId: number): number;
/**
 * Reads the status code for the specified volume lock request.
 * @param lockRequest Identifier returned for a request to lock a volume.
 * @returns The lock request's status word, or zero when no status is resolved. Reading status 3 can acknowledge a pending flag.
 */
declare function GetVolumeLockRequestStatus(lockRequest: number): number;
/**
 * Reads the volume's rotation about its three axes.
 * @param volume Handle of a world volume, as returned by a volume creation call.
 * @returns Three components describing the volume's orientation.
 */
declare function GetVolumeRotation(volume: number): Vector3;
/**
 * Returns the volume's scale along its three local axes. Failure yields a zero vector.
 * @param volume Handle of a world volume, as returned by a volume creation call.
 * @returns Three local-axis scale components. A failed lookup gives a zero vector.
 */
declare function GetVolumeScale(volume: number): Vector3;
/**
 * Returns a volume type hash based on the volume's capabilities, or zero for an unknown type.
 * @param volume Handle of the volume whose type is requested.
 * @returns 32-bit hash.
 */
declare function GetVolumeTypeHash(volume: number): number;
/**
 * Reads the threshold associated with a wanted level.
 * @param wantedLevel Wanted-level value or threshold in the game's wanted-level scale. Seen in the game: 2, 6.
 * @returns Threshold associated with a wanted level.
 */
declare function GetWantedLevelThreshold(wantedLevel: number): number;
/**
 * Reads the player's wanted score in points. Returns -1 if the law record is unavailable.
 * @param playerPed Current player character, normally PlayerPedId().
 * @returns Wanted score in points, or -1 if unavailable.
 */
declare function GetWantedScore(playerPed: Ped): number;
/**
 * Looks up the water surface elevation including waves. Returns whether water was found.
 * @param position World-space location as x, y and z in metres.
 * @returns found (boolean) - True for a successful query. Consume the output fields only on success. ; height (number) - Water surface elevation.
 */
declare function GetWaterHeight(position: Place): [boolean, number];
/**
 * Looks up water elevation with the wave contribution excluded. The return indicates a successful sample.
 * @param position World-space location as x, y and z in metres.
 * @returns found (boolean) - True for a successful query. Consume the output fields only on success. ; height (number) - Water surface elevation.
 */
declare function GetWaterHeightNoWaves(position: Place): [boolean, number];
/**
 * Reads the world position of the current map waypoint. Check that a waypoint is active first.
 * @returns A three-component position in world coordinates.
 */
declare function GetWaypointCoords(): Vector3;
/**
 * Returns the distance along the route at the selected waypoint.
 * @param recordingId 32-bit identifier for a waypoint recording. Use the same identifier for loading and playback.
 * @param pointIndex Index of a point in the supplied recording.
 * @returns The distance along the route at the selected waypoint.
 */
declare function GetWaypointDistanceAlongRoute(recordingId: number, pointIndex: number): number;
/**
 * Lists the pieces the held weapon has now.
 * @param weaponObject The weapon held: GetCurrentPedWeaponEntityIndex(ped, 0).
 * @returns found (boolean) - false without a weapon. ; components (Hash[]) - The hashes of its pieces.
 */
declare function GetWeaponObjectComponentHashes(weaponObject: Entity): [boolean, number[]];
/**
 * Takes the weapon out of the hand of a ped and gives it as an object: the ped drops it, as in the previous game.
 * @param ped Ped who holds a weapon.
 * @returns The weapon, now an object of the world, or 0.
 */
declare function GetWeaponObjectFromPed(ped: Ped): Entity;
/**
 * Reads the weapon code stored on the object or zero if absent.
 * @param object Handle of an existing object.
 * @returns Reads the weapon code stored on the object or zero if absent.
 */
declare function GetWeaponObjectItemId(object: Entity): number;
/**
 * Returns a 32-bit key from a weapon object, or zero if the object or component is missing.
 * @param weaponObject Live weapon object whose component is queried.
 * @returns A value of type uint32.
 */
declare function GetWeaponObjectModeId(weaponObject: Entity): number;
/**
 * Lists the pieces of a weapon preset of the game: the weapon as a character, a gang or a mission carries it.
 * @param preset Name or hash of a preset, for example weaponpreset_autorifle_carbine_character_raul_02.
 * @returns components (Hash[]) - The hashes of its pieces. Empty when the preset is unknown or has none.
 */
declare function GetWeaponPresetComponents(preset: Hash): number[];
/**
 * Looks up the group assigned to a weapon definition.
 * @param weaponHash Weapon definition name or hash, for example weaponspec_autorifle_special_default.
 * @returns Group hash, or 0 for an unknown definition. Examples include rifle 0x39D5C192 and shotgun 0x33431399.
 */
declare function GetWeapontypeGroup(weaponHash: Hash): number;
/**
 * Reads the two weathers of a moment, how they blend, and their temperatures: in Celsius, or in the unit the player chose.
 * @param sampleTime Time passed to the weather sampler. Samples include 0 and 24.
 * @param useDisplayUnits False leaves Celsius values in place. True allows the unit setting to select Fahrenheit.
 * @returns firstWeatherKey (Hash) - The first weather. ; secondWeatherKey (Hash) - The second one. ; blend (number) - How far it has gone from the first to the second. ; firstTemperature (number) - The temperature of the first. ; secondTemperature (number) - The temperature of the second.
 */
declare function GetWeatherBlendAndTemperaturesAtTime(sampleTime: number, useDisplayUnits: boolean): [number, number, number, number, number];
/**
 * Returns a value associated with a weather type for use during transitions. Its unit is unknown.
 * @param weatherType Key of the current or next weather type.
 * @param alternate Enables an extra check when selecting the weather value.
 * @returns Single-precision number. Reads a weather-related floating-point value for a selector and can apply an additional condition.
 */
declare function GetWeatherBlendValue(weatherType: Hash, alternate: boolean): number;
/**
 * Returns the magnitude of the sampled wind vector.
 * @returns Nonnegative wind-vector magnitude. Physical speed units are not confirmed yet.
 */
declare function GetWindSpeed(): number;
/**
 * The line that goes from the camera through a point of the screen: the opposite of GetScreenCoordFromWorldCoord.
 * @param screenX From 0 at the left of the picture to 1 at the right.
 * @param screenY From 0 at the top to 1 at the bottom.
 * @returns eye (vector3) - Where the camera is. ; direction (vector3) - Where this point of the screen leads, 1 metre long.
 */
declare function GetWorldCoordFromScreenCoord(screenX: number, screenY: number): [Vector3, Vector3];
/**
 * Returns a group code or zero for a missing group or invalid index.
 * @param groupId World event group ID.
 * @param index Zero-based index below the number of codes.
 * @returns Returns a group code or zero for a missing group or invalid index.
 */
declare function GetWorldEventGroupCodeAtIndex(groupId: number, index: number): number;
/**
 * Reads a world-event instance's status.
 * @param worldEvent World-event instance handle including its generation.
 * @returns Instance status code. The enumeration is not known yet.
 */
declare function GetWorldEventInstanceStatus(worldEvent: number): number;
/**
 * Rotates a local point by the three Euler angles in degrees and adds the origin to return its world position.
 * @param origin World origin of the local coordinate system.
 * @param euler Rotation about the three axes, in degrees.
 * @param localPoint Coordinates relative to the supplied origin before rotation.
 * @returns Three-component vector.
 */
declare function GetWorldPointFromEulerTransform(origin: Place, euler: Place, localPoint: Place): Vector3;
/**
 * Returns the position of a bone of an entity.
 * @param entity The entity.
 * @param boneIndex Index given by GetEntityBoneIndexByName.
 * @returns Where the bone is in the world; vector3(0, 0, 0) for a wrong index.
 */
declare function GetWorldPositionOfEntityBone(entity: Entity, boneIndex: number): Vector3;
/**
 * Returns the state of the world in place in a zone.
 * @param zone What the state applies to, such as a race track (0x9F4E7E44: Gellhorn).
 * @returns The state in place, 0 when the zone is not loaded.
 */
declare function GetWorldState(zone: Hash): number;
/**
 * Returns the calendar year of a nonnegative timestamp in seconds since 1 January 1970.
 * @param timestamp Whole seconds since 1 January 1970. Calendar component queries are established for nonnegative values.
 * @returns Signed 32-bit integer. Returns the calendar year of a nonnegative timestamp in seconds since 1 January 1970.
 */
declare function GetYearFromTimestamp(timestamp: number): number;
/**
 * Gives a ped one of the loadouts of the game: its weapons, with their pieces and their ammunition.
 * @param ped Handle of the target ped.
 * @param collectionHash The loadout: weapon-loadouts.md has the list and what each one gives, for example "LO_AMBIENT_AGGRESSIVE".
 * @param loadoutHash Always "loadout".
 */
declare function GiveWeaponCollectionToPed(ped: Ped, collectionHash: Hash, loadoutHash: Hash): void;
/**
 * Puts pieces on the weapon a ped holds, at once: barrel, magazine, sight, grip, finish...
 * @param weaponObject The weapon held: GetCurrentPedWeaponEntityIndex(ped, 0).
 * @param components Names or hashes of pieces, 40 at most. The game leaves out the unknown ones and those that do not fit this weapon.
 * @returns true when the game took the request, false without a weapon or with an empty list.
 */
declare function GiveWeaponComponentsToWeaponObject(weaponObject: Entity, components: Hash[]): boolean;
/**
 * Gives a weapon of the catalogue to a ped, within a few frames. Gifts follow one another.
 * @param ped Ped to give the weapon to.
 * @param weaponHash Name or hash of the weapon, from GetModelCatalog("weapons"), for example weaponspec_pistol_polymer_default.
 * @param ammo Rounds added to those the ped has of this kind. Without a number: those the game gives with the weapon.
 * @param isHidden No effect yet.
 * @param equipNow true puts it in hand.
 * @param components Names or hashes of the pieces the weapon comes with and keeps, 40 at most: GetWeaponComponents lists them. Each takes the place of the original one of the same slot, and the other slots keep theirs. A list with a piece of the slot frame, like that of a preset, or of the slot whole, is the whole weapon: nothing is added to it. Without a list: the original pieces.
 */
declare function GiveWeaponToPed(ped: Ped, weaponHash: Hash, ammo?: number, isHidden?: boolean, equipNow?: boolean, components?: Hash[]): void;
/**
 * Tests whether the animation dictionary has finished streaming.
 * @param dictHash Name key of an animation dictionary.
 * @returns True if the animation dictionary has finished streaming, otherwise false.
 */
declare function HasAnimDictLoaded(dictHash: Hash): boolean;
/**
 * Tests an animation event tag on the entity.
 * @param entity Entity playing the animation.
 * @param animEvent Animation event tag.
 * @returns True if the animation event has fired.
 */
declare function HasAnimEventFired(entity: Entity, animEvent: Hash): boolean;
/**
 * Checks whether at least one scripted conversation is registered, regardless of playback state.
 * @param currentScriptOnly True for conversations owned by the current script, false for all scripts.
 * @returns Checks whether at least one scripted conversation is registered, regardless of playback state.
 */
declare function HasAnyScriptedConversation(currentScriptOnly: boolean): boolean;
/**
 * Checks for bullet impacts in a region around the supplied point.
 * @param center World-space location as x, y and z in metres.
 * @param radius Search or effect radius in metres, measured from the center.
 * @param filterA Independent filtering switch at this position. Its selection rule is not confirmed yet.
 * @param filterB Independent filtering switch at this position. Its selection rule is not confirmed yet.
 * @returns Checks for bullet impacts in a region around the supplied point.
 */
declare function HasBulletImpactedInArea(center: Place, radius: number, filterA: boolean, filterB: boolean): boolean;
/**
 * Tests whether a movement clip set is resident.
 * @param clipHash Name key of a movement clip set.
 * @returns True if a movement clip set is resident, otherwise false.
 */
declare function HasClipSetLoaded(clipHash: Hash): boolean;
/**
 * Tests whether collision data has loaded around the entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if collision data has loaded around the entity.
 */
declare function HasCollisionLoadedAroundEntity(entity: Entity): boolean;
/**
 * Tests whether world collision data is loaded around the supplied point.
 * @param position World position in metres, ordered x, y, z.
 * @returns True if world collision data is loaded around the supplied point.
 */
declare function HasCollisionLoadedAroundPosition(position: Place): boolean;
/**
 * Tests whether the entity's damage history includes an object.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the entity's damage history includes an object.
 */
declare function HasEntityBeenDamagedByAnyObject(entity: Entity): boolean;
/**
 * Tests whether the entity's damage history includes a ped.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the entity's damage history includes a ped.
 */
declare function HasEntityBeenDamagedByAnyPed(entity: Entity): boolean;
/**
 * Tests whether the entity's damage history includes a vehicle.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the entity's damage history includes a vehicle.
 */
declare function HasEntityBeenDamagedByAnyVehicle(entity: Entity): boolean;
/**
 * Tests whether the damage history attributes damage to the specified source.
 * @param entity Current handle of the world entity to inspect or change.
 * @param damager Handle of the candidate damage source.
 * @param includeVehicle Includes an additional damage-source check for a ped and its vehicle. Exact attribution depends on the source. Seen in the game: 1.
 * @param damageOption Second attribution switch. Its independent effect is not confirmed yet. Seen in the game: 1.
 * @returns True if the damage history attributes damage to the specified source.
 */
declare function HasEntityBeenDamagedByEntity(entity: Entity, damager: Entity, includeVehicle?: boolean, damageOption?: boolean): boolean;
/**
 * Checks damage attributed to the given source by cause and age.
 * @param entity Entity that took the damage.
 * @param damager Damage source to look up.
 * @param causeCode Comparison code derived from the damage cause.
 * @param maxAge Inclusive age limit, zero skips the limit for the direct source. Unit not confirmed yet.
 * @param includeVehicle Also check the vehicle driven by the source.
 * @param includeRelated Also check another linked entity when eligible.
 * @returns True when the documented test succeeds, otherwise false.
 */
declare function HasEntityBeenDamagedByEntityWithFilter(entity: Entity, damager: Entity, causeCode: number, maxAge: number, includeVehicle: boolean, includeRelated: boolean): boolean;
/**
 * Checks whether recorded damage matches any selected source or the additional cause group.
 * @param entity Live entity handle.
 * @param sourceFlags Combine 1 for a character, 2 for a vehicle or related impact, 4 for an object, 8 for all three, and 16 to add a cause filter.
 * @param causeMode With flag 16, select a cause group from 1 to 3. Use 0 otherwise. The groups are still unidentified.
 * @returns Checks whether recorded damage matches any selected source or the additional cause group.
 */
declare function HasEntityBeenDamagedBySourceType(entity: Entity, sourceFlags: number, causeMode: number): boolean;
/**
 * Tests whether there is a clear line of sight from the entity to the world point.
 * @param source Handle of the entity at the start of the sight line.
 * @param position World position in metres, ordered x, y, z.
 * @param losOptionA False adds filter bit 24 to the sight query. The affected obstruction class is not confirmed yet. Seen in the game: 1.
 * @param losOptionB True adds filter bit 29 to the sight query. The affected obstruction class is not confirmed yet. Seen in the game: 1.
 * @returns True if there is a clear line of sight from the entity to the world point.
 */
declare function HasEntityClearLosToCoord(source: Entity, position: Place, losOptionA?: boolean, losOptionB?: boolean): boolean;
/**
 * Tests whether there is a clear line of sight from source to target under the selected filters.
 * @param source Handle of the entity at the start of the sight line.
 * @param target Handle of the target entity.
 * @param losOptionA False adds filter bit 24 to the sight query. The affected obstruction class is not confirmed yet. Seen in the game: 1, 0.
 * @param losOptionB True adds filter bit 29 to the sight query. The affected obstruction class is not confirmed yet. Seen in the game: 1, 0.
 * @returns True if there is a clear line of sight from source to target under the selected filters.
 */
declare function HasEntityClearLosToEntity(source: Entity, target: Entity, losOptionA?: boolean, losOptionB?: boolean): boolean;
/**
 * Tests whether the entity has registered a collision.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the entity has registered a collision.
 */
declare function HasEntityCollidedWithAnything(entity: Entity): boolean;
/**
 * Checks if a source exceeds a share of the damage taken. A zero threshold checks for its presence.
 * @param victim Entity whose damage history is checked.
 * @param source Entity to look up as the damage source.
 * @param maxAge Inclusive age limit in game timer units, or zero for all retained history.
 * @param share Fraction from 0 to 1 to exceed. Zero tests for any matching entry.
 * @returns Checks if a source exceeds a share of the damage taken. A zero threshold checks for its presence.
 */
declare function HasEntityDamageShareAboveThreshold(victim: Entity, source: Entity, maxAge: number, share: number): boolean;
/**
 * Checks whether the first entity is recorded as a direct source of damage to the second.
 * @param source Entity to look up as the damage source.
 * @param victim Entity whose damage history is checked.
 * @returns Checks whether the first entity is recorded as a direct source of damage to the second.
 */
declare function HasEntityDirectlyDamagedEntity(source: Entity, victim: Entity): boolean;
/**
 * Checks for an incident entry by code. Zero and a missing incident return false.
 * @param incidentId Active incident ID.
 * @param entryCode Nonzero incident entry key.
 * @returns Checks for an incident entry by code. Zero and a missing incident return false.
 */
declare function HasIncidentEntryByCode(incidentId: number, entryCode: number): boolean;
/**
 * Checks whether the immediate vehicle-population update has finished.
 * @returns true if the immediate vehicle-population update has finished, otherwise false.
 */
declare function HasInstantFillVehiclePopulationFinished(): boolean;
/**
 * Checks the current loading state of the model.
 * @param model Model name or signed/unsigned 32-bit hash from the appropriate catalogue.
 * @returns true once the model is loaded, otherwise false.
 */
declare function HasModelLoaded(model: Hash): boolean;
/**
 * Checks whether the specified streaming model is loaded.
 * @param modelId Model name, or its hash (GetHashKey).
 * @returns True if the specified streaming model is loaded, otherwise false.
 */
declare function HasModelLoaded(modelId: Hash): boolean;
/**
 * Checks whether the model associated with a key is loaded. A missing key returns false.
 * @param key Key of the record that identifies the model.
 * @returns The outcome of the test described here.
 */
declare function HasModelLoadedByKey(key: number): boolean;
/**
 * Checks whether a movement asset is loaded for the ped.
 * @param motionHash Way of moving, by its name or its hash: "normal", "casual", "jogger", "brave", "heavy", "agitated", "nervous", "angry", "furious", "scared", "panic", "dazed", "on_fire", "stealth", "combat" or "downed" (wounded on the ground). One the model does not have never loads.
 * @param ped Handle of the target ped.
 * @returns true if a movement asset is loaded for the ped, otherwise false.
 */
declare function HasMotionTypeAssetLoaded(motionHash: Hash, ped: Ped): boolean;
/**
 * Tells whether a file of particle effects is loaded.
 * @param assetHash Name of the effect file, for example scr_act_race_st, or its key.
 * @returns true when the file is loaded, otherwise false.
 */
declare function HasNamedPtfxAssetLoaded(assetHash: Hash): boolean;
/**
 * Tests whether a vehicle has nitrous equipment fitted.
 * @param vehicle Live vehicle whose component or surface the operation accesses.
 * @returns True if the vehicle has nitrous fitted.
 */
declare function HasNitrous(vehicle: Vehicle): boolean;
/**
 * Tests whether the object is broken under the selected test.
 * @param object Handle of the world object. Fragment operations require a destructible object.
 * @param extendedCheck True includes an additional object state in the broken test. False checks the primary broken flag. Seen in the game: 1, 0.
 * @returns True if the object is broken under the selected test.
 */
declare function HasObjectBeenBroken(object: Prop, extendedCheck: boolean): boolean;
/**
 * Checks whether the object has a nonzero interaction amount.
 * @param object World object to check.
 * @returns Checks whether the object has a nonzero interaction amount.
 */
declare function HasObjectItemInteractionAmount(object: Entity): boolean;
/**
 * Checks whether the ped matches the local player's last shove record within the given number of milliseconds, including the limit.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param windowMs Look-back interval in milliseconds.
 * @returns true if a shove within a time window is detected, otherwise false.
 */
declare function HasPedBeenShovedRecently(ped: Ped, windowMs: number): boolean;
/**
 * Returns true when the preset no longer needs loading. For a valid ped, an unknown hash or a preset with no applicable resource also returns true.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param presetHash Identifier of the preset appropriate to this action.
 * @returns true if the emotional preset is loaded for the ped, otherwise false.
 */
declare function HasPedEmotionalPresetLoaded(ped: Ped, presetHash: Hash): boolean;
/**
 * Checks that the selected event has a nonzero timestamp and is strictly newer than the specified time limit.
 * @param ped Handle of the target ped.
 * @param selector Event type whose timestamp is checked.
 * @param windowMs Time limit in milliseconds. The upper bound is excluded.
 * @returns Boolean result of the test.
 */
declare function HasPedEventOccurredWithinTime(ped: Ped, selector: number, windowMs: number): boolean;
/**
 * Checks whether the ped possesses the specified weapon.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param weaponHash Weapon definition name or 32-bit hash from the weapons catalogue.
 * @returns true if the ped possesses the specified weapon, otherwise false.
 */
declare function HasPedGotWeapon(ped: Ped, weaponHash: Hash): boolean;
/**
 * Checks whether the ped fired during a time window.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param timeWindow Look-back interval in seconds. The elapsed time must be strictly less than this window.
 * @returns true if the ped fired during a time window, otherwise false.
 */
declare function HasPedShotRecently(ped: Ped, timeWindow: number): boolean;
/**
 * Tests whether an active law search has recently located the player for this incident.
 * @param playerPed Current player character, normally PlayerPedId().
 * @param incidentKey Law incident lookup key for this player. Zero selects the current entry.
 * @param includeFiltered True also accepts an incident normally excluded by the status filter. False applies the filter.
 * @returns True if an incident record exists and the recorded search timestamp is less than 604,800,000 game milliseconds old (seven days).
 */
declare function HasPlayerBeenFoundByLawActiveSearch(playerPed: Ped, incidentKey: number, includeFiltered: boolean): boolean;
/**
 * Says whether a load asked for with RequestPropSet2 is there.
 * @param propSetKey 32-bit identifier of a prop-set definition.
 * @returns True if the requested prop-set definition has loaded.
 */
declare function HasPropSetLoaded2(propSetKey: Hash): boolean;
/**
 * Tests the age of an event in the ped's fourth tracker.
 * @param ped Ped whose reaction, profile or event history is used.
 * @param historyType Event index within the history bank.
 * @param timeWindow Positive duration in the event clock's units.
 * @param historyBank Index of the event-history bank inside the tracker. Which values are valid is not known yet.
 * @returns True while the event timestamp plus the window is later than the current clock.
 */
declare function HasRecentPedTrackerEvent(ped: Ped, historyType: number, timeWindow: number, historyBank: number): boolean;
/**
 * Checks whether the requested carriable configuration is loaded.
 * @param configHash 32-bit configuration identifier.
 * @param entity World entity affected by the operation.
 * @returns true if the requested carriable configuration is loaded, otherwise false.
 */
declare function HasRequestedCarriableConfigLoaded(configHash: Hash, entity: Entity): boolean;
/**
 * Checks whether the selected GPS slot contains a route.
 * @param slot GPS route slot, from 0 to 3. The game uses 1 to 3.
 * @returns true if the selected GPS slot contains a route, otherwise false.
 */
declare function HasRouteInGpsSlot(slot: number): boolean;
/**
 * Checks whether the requested scenario type is loaded.
 * @param scenarioHash Name key of a scenario streaming asset.
 * @returns True if the requested scenario type is loaded, otherwise false.
 */
declare function HasScenarioTypeLoaded(scenarioHash: Hash): boolean;
/**
 * Checks whether the counter has reached or exceeded its target. Returns false if the counter or its definition is missing.
 * @param recordId Record ID.
 * @param counterKey Hash of the counter in this record.
 * @returns Checks whether the counter has reached or exceeded its target. Returns false if the counter or its definition is missing.
 */
declare function HasScriptRecordCounterReachedTarget(recordId: number, counterKey: Hash): boolean;
/**
 * Checks whether the selected metro entry exists. The train may still be missing from the world.
 * @returns Checks whether the selected metro entry exists. The train may still be missing from the world.
 */
declare function HasSelectedMetroRouteEntry(): boolean;
/**
 * Tells whether a reserved sound set is loaded. It does not prove that the set exists: DoesSoundSetHaveSound does.
 * @param soundSetId Index returned by RequestSoundSet.
 * @returns True once the sound set is loaded, and for a name the game does not have too.
 */
declare function HasSoundSetLoaded(soundSetId: number): boolean;
/**
 * Tells whether a dictionary of pictures is loaded.
 * @param dictionary Name of a dictionary of pictures, for example 'blips' (the icons of the map), or its number as a text. The names: pictures.md.
 * @returns true once its pictures can be drawn.
 */
declare function HasStreamedTxdLoaded(dictionary: Hash): boolean;
/**
 * Checks whether the train is loaded.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @returns true if the train is loaded, otherwise false.
 */
declare function HasTrainLoaded(vehicle: Vehicle): boolean;
/**
 * Checks whether the requested vehicle asset is loaded.
 * @param modelId Model name, or its hash (GetHashKey).
 * @returns true if the requested vehicle asset is loaded, otherwise false.
 */
declare function HasVehicleAssetLoaded(modelId: Hash): boolean;
/**
 * Checks whether the vehicle has a link to another entity.
 * @param vehicle Vehicle to inspect or change.
 * @returns Checks whether the vehicle has a link to another entity.
 */
declare function HasVehicleLinkedEntity(vehicle: Vehicle): boolean;
/**
 * Tells whether the held weapon has a piece.
 * @param weaponObject The weapon held: GetCurrentPedWeaponEntityIndex(ped, 0).
 * @param component Name or hash of the piece.
 * @returns true when the weapon has this piece.
 */
declare function HasWeaponGotWeaponComponent(weaponObject: Entity, component: Hash): boolean;
/**
 * Checks whether the record defines at least one counter and all counters have reached their targets.
 * @param recordId Record ID.
 * @returns Checks whether the record defines at least one counter and all counters have reached their targets.
 */
declare function HaveAllScriptRecordCountersReachedTarget(recordId: number): boolean;
/**
 * Tells whether the parts asked for the vehicle are loaded and fitted.
 * @param vehicle The vehicle, just created or just dressed.
 * @returns Tells whether the parts asked for the vehicle are loaded and fitted.
 */
declare function HaveVehicleModsStreamedIn(vehicle: Vehicle): boolean;
/**
 * Hides one HUD component for this tick.
 * @param component the HUD component, from 0 (the root) to 124
 */
declare function HideHudComponentThisFrame(component: number): void;
/**
 * Changes the presentation state of the character's weapons.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @param visibilityMode Selects one of two weapon presentation states. Both values occur. Which state hides the weapon needs a visual check.
 */
declare function HidePedWeapons(ped: Ped, visibilityMode: boolean): void;
/**
 * Fills the streets and places around the player at once, instead of little by little. Call it after SetScenarioGroupEnabledHash to see a place come to life.
 */
declare function InstantlyFillPedPopulation(): void;
/**
 * Requests an immediate update of the vehicle population.
 */
declare function InstantlyFillVehiclePopulation(): void;
/**
 * Interpolates between the endpoints using the selected curve. The input and the resulting weight are clamped to 0-1. Curve 0 gives linear interpolation.
 * @param curveIndex Selects an interpolation curve. The complete set of valid indices is unknown.
 * @param fraction Dimensionless interpolation weight. Values are clamped to 0-1.
 * @param startValue Start of the interpolation, in the same units as the end value.
 * @param endValue End of the interpolation, in the same units as the start value.
 * @returns Single-precision number. Curve 0 gives linear interpolation.
 */
declare function InterpolateByCurve(curveIndex: number, fraction: number, startValue: number, endValue: number): number;
/**
 * Tests a line or segment against an oriented box. On success, writes the hit point, the scaled face vector and the signed distance.
 * @param shapeCenter Shape center in world coordinates.
 * @param rotation Three rotation angles in degrees.
 * @param boxSize Positive full box dimensions along its three local axes.
 * @param segmentStart Starting point of the line or segment.
 * @param segmentEnd Second point, distinct from the first, defining the direction.
 * @param segmentOnly True to require a hit between the two points, including either endpoint.
 * @param rotationOrder Rotation order from 0 through 5.
 * @returns result (boolean) - Tests a line or segment against an oriented box. On success, writes the hit point, the scaled face vector and the signed distance. ; hitOut (vector3) - Intersection point on success. ; faceOut (vector3) - Axis pointing to the hit face, scaled by the corresponding half-size. ; distanceOut (number) - Signed distance from the start. Ignore this output on failure.
 */
declare function IntersectLineWithOrientedBox(shapeCenter: Place, rotation: Place, boxSize: Place, segmentStart: Place, segmentEnd: Place, segmentOnly: boolean, rotationOrder: number): [boolean, Vector3, Vector3, number];
/**
 * Tests a line or segment against an oriented flat-ended cylinder and returns the point, normal and signed distance.
 * @param shapeCenter Shape center in world coordinates.
 * @param rotation Three rotation angles in degrees.
 * @param halfHeight Strictly positive half-height along the cylinder's local vertical axis.
 * @param cylinderRadius Strictly positive radius of the circular cross section.
 * @param segmentStart Starting point of the line or segment.
 * @param segmentEnd Second point, distinct from the first, defining the direction.
 * @param segmentOnly True to require a hit between the two points, including either endpoint.
 * @param rotationOrder Rotation order from 0 through 5.
 * @returns result (boolean) - Tests a line or segment against an oriented flat-ended cylinder and returns the point, normal and signed distance. ; hitOut (vector3) - Intersection point on success. ; normalOut (vector3) - Surface normal. ; distanceOut (number) - Signed distance from the start. Ignore this output on failure.
 */
declare function IntersectLineWithOrientedCylinder(shapeCenter: Place, rotation: Place, halfHeight: number, cylinderRadius: number, segmentStart: Place, segmentEnd: Place, segmentOnly: boolean, rotationOrder: number): [boolean, Vector3, Vector3, number];
/**
 * Tests a line or segment against a rectangle defined by its center and two adjacent side midpoints. Writes the hit point and signed distance.
 * @param shapeCenter Shape center in world coordinates.
 * @param axisPointA Midpoint of one side, half a width from the center.
 * @param axisPointB Midpoint of the adjacent side along the second axis perpendicular to the first.
 * @param segmentStart Starting point of the line or segment.
 * @param segmentEnd Second point, distinct from the first, defining the direction.
 * @param bothSides True to accept either side of the plane. Otherwise the axis order determines the accepted side.
 * @param segmentOnly True to require a hit between the two points, including either endpoint.
 * @returns result (boolean) - Tests a line or segment against a rectangle defined by its center and two adjacent side midpoints. Writes the hit point and signed distance. ; hitOut (vector3) - Intersection point on success. ; distanceOut (number) - Signed distance from the start. Ignore this output on failure.
 */
declare function IntersectLineWithRectangle(shapeCenter: Place, axisPointA: Place, axisPointB: Place, segmentStart: Place, segmentEnd: Place, bothSides: boolean, segmentOnly: boolean): [boolean, Vector3, number];
/**
 * Returns the ped's inventory ID, or -1 if unavailable.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @returns The ped's inventory ID, or -1 if unavailable.
 */
declare function InventoryGetInventoryIdFromPed(ped: Ped): number;
/**
 * Reads an inventory instance by its unique identifier.
 * @param inventoryId ID of the inventory to use.
 * @param itemGuid Unique identifier of the existing inventory instance, sixteen bytes.
 * @returns found (boolean) - True on successful lookup. Otherwise the record is empty. ; outInstance (bytes[64]) - Item instance, optional parent, slot, quantity and child count.
 */
declare function InventoryGetInventoryItem(inventoryId: number, itemGuid: Uint8Array | string): [boolean, string];
/**
 * Reads a direct child of an inventory instance by index.
 * @param inventoryId ID of the inventory to use.
 * @param parentGuid Unique instance ID of the parent container, sixteen bytes.
 * @param childIndex Zero-based index in the parent's complete list of direct children.
 * @returns found (boolean) - True on successful lookup. Otherwise the record is empty. ; outInstance (bytes[64]) - Item instance, optional parent, slot, quantity and child count.
 */
declare function InventoryGetInventoryItemChild(inventoryId: number, parentGuid: Uint8Array | string, childIndex: number): [boolean, string];
/**
 * Returns the total quantity of the requested item across matching inventory stacks.
 * @param inventoryId Inventory ID from InventoryGetInventoryIdFromPed. -1 denotes an unavailable inventory.
 * @param itemHash Item definition name or hash. "currency_cash" selects cash.
 * @param filter true applies an extra item filter. Its selection criteria remain unknown.
 * @returns The total quantity of the requested item across matching inventory stacks.
 */
declare function InventoryGetInventoryItemCountWithItemId(inventoryId: number, itemHash: Hash, filter: boolean): number | string;
/**
 * Reads one inventory item from a filtered collection.
 * @param inventoryCollection Handle returned by the inventory collection creator. Live collection slots range from 0 through 4.
 * @param collectionIndex Zero-based index below the size returned when the collection was created.
 * @returns found (boolean) - True on successful lookup. Read the output only after success. ; outInstance (bytes[64]) - Item instance, optional parent, slot, quantity and child count.
 */
declare function InventoryGetItemFromCollectionIndex(inventoryCollection: number, collectionIndex: number): [boolean, string];
/**
 * Releases a collection produced by an inventory filter.
 * @param inventoryCollection Handle returned by the inventory collection creator. Live collection slots range from 0 through 4.
 * @returns True if a live collection was released. An inactive or out-of-range handle returns false.
 */
declare function InventoryReleaseItemCollection(inventoryCollection: number): boolean;
/**
 * Checks if the selected inverse-kinematics channel is active on a ped. Unsupported selectors return false.
 * @param ped Character whose state or task is being inspected or changed.
 * @param queryChannel IK group selector, 0-6. Each selects one or two internal solvers. Limb names are not confirmed yet.
 * @returns True if any solver associated with the selector is active.
 */
declare function InverseKinematicsIsActive(ped: Ped, queryChannel: number): boolean;
/**
 * Disables or re-enables a group of inverse-kinematics solvers on the ped.
 * @param ped Character whose state or task is being inspected or changed.
 * @param disableChannel IK group selector, 0-8. Some selectors affect multiple solvers.
 * @param disabled True disables the selected group, false re-enables it.
 */
declare function InverseKinematicsSetDisabledForPed(ped: Ped, disableChannel: number, disabled: boolean): void;
/**
 * Checks whether the aiming camera is active.
 * @returns True if the aiming camera is active.
 */
declare function IsAimCamActive(): boolean;
/**
 * Reports whether ambient speech is suppressed for the ped.
 * @param ped Ped whose speech, audio or path state is used. Supply a live ped handle.
 * @returns True if ambient speech is suppressed for the ped, otherwise false.
 */
declare function IsAmbientSpeechDisabled(ped: Ped): boolean;
/**
 * Tests whether ambient speech is playing on the ped.
 * @param ped Ped whose speech, audio or path state is used. Supply a live ped handle.
 * @returns True if ambient speech is playing on the ped, otherwise false.
 */
declare function IsAmbientSpeechPlaying(ped: Ped): boolean;
/**
 * Checks whether the animal has been skinned.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the animal has been skinned, otherwise false.
 */
declare function IsAnimalSkinned(ped: Ped): boolean;
/**
 * Tests for a playing conversation, optionally restricted to the current script.
 * @param currentScriptOnly True supplies the current script identifier to the conversation search. False searches with a zero script filter. Seen in the game: false, true.
 * @returns Tests for a playing conversation, optionally restricted to the current script.
 */
declare function IsAnyConversationPlaying(currentScriptOnly: boolean): boolean;
/**
 * Checks for peds hostile to the specified ped near a point.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param position World coordinates of the point, in metres.
 * @param radius Radius measured from the supplied centre, in metres.
 * @returns true if peds hostile to the specified ped near a point is detected, otherwise false.
 */
declare function IsAnyHostilePedNearPoint(ped: Ped, position: Place, radius: number): boolean;
/**
 * Tells whether a ped is speaking, alone or in a conversation.
 * @param ped Number of the ped.
 * @returns true while the ped speaks, otherwise false.
 */
declare function IsAnySpeechPlaying(ped: Ped): boolean;
/**
 * Checks for a tracked point inside the volume. The search can be limited to the local player and can skip the second list. The source of the points is unknown.
 * @param volumeId Existing volume ID.
 * @param restrictToPlayer True restricts points to the local player ped. False allows all tracked points.
 * @param skipSecondList True skips the second list of points.
 * @returns Checks for a tracked point inside the volume. The search can be limited to the local player and can skip the second list. The source of the points is unknown.
 */
declare function IsAnyTrackedPointInVolume(volumeId: number, restrictToPlayer: boolean, skipSecondList: boolean): boolean;
/**
 * Checks whether a box contains an entity matching the filters. One entity can be excluded.
 * @param lowerCorner Lower corner of the box on each axis.
 * @param upperCorner Upper corner of the box on each axis.
 * @param filterA First occupancy filter, meaning not confirmed yet.
 * @param checkVehicles Likely includes vehicles. Test separately.
 * @param checkPeds Likely includes peds. Test separately.
 * @param filterD Fourth search filter, meaning unknown.
 * @param filterE Fifth search filter, meaning unknown.
 * @param ignoreEntity Entity to exclude from the query or an empty handle.
 * @param filterF Final option shared by the occupancy checks.
 * @returns Checks whether a box contains an entity matching the filters. One entity can be excluded.
 */
declare function IsAreaOccupied(lowerCorner: Place, upperCorner: Place, filterA: boolean, checkVehicles: boolean, checkPeds: boolean, filterD: boolean, filterE: boolean, ignoreEntity: Entity, filterF: boolean): boolean;
/**
 * Checks whether the local player has an active assisted route with points.
 * @returns Checks whether the local player has an active assisted route with points.
 */
declare function IsAssistedMovementRouteActive(): boolean;
/**
 * Checks whether an audio entry and its parent set are ready.
 * @param audioEntry Reserved audio entry index from 0 to 31.
 * @returns Checks whether an audio entry and its parent set are ready.
 */
declare function IsAudioDepotEntryReady(audioEntry: number): boolean;
/**
 * Checks whether the reserved audio set has content for the selected depot.
 * @param audioSet Reserved audio set index from 0 to 15.
 * @returns Checks whether the reserved audio set has content for the selected depot.
 */
declare function IsAudioDepotSetReady(audioSet: number): boolean;
/**
 * Checks whether a thread belongs to a background script.
 * @param threadId Thread ID, distinct from the script index.
 * @returns Checks whether a thread belongs to a background script.
 */
declare function IsBackgroundScript(threadId: number): boolean;
/**
 * Reports whether the marker is attached to a world entity.
 * @param blip Handle of a map marker, as returned when a marker is created.
 * @returns True if the marker is attached to a world entity, otherwise false.
 */
declare function IsBlipAttachedToAnyEntity(blip: number): boolean;
/**
 * Checks whether the boat anchor is engaged.
 * @param boat Live boat with an anchor.
 * @returns Checks whether the boat anchor is engaged.
 */
declare function IsBoatAnchored(boat: Entity): boolean;
/**
 * Checks whether the boat is grounded.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param probeTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet. Seen in the game: 0.
 * @param depthTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet. Seen in the game: -1, 3.
 * @returns true if the boat is grounded, otherwise false.
 */
declare function IsBoatGrounded(vehicle: Vehicle, probeTuning: number, depthTuning: number): boolean;
/**
 * Checks for bullets in a spherical region with an optional ownership filter.
 * @param center World-space location as x, y and z in metres.
 * @param radius Search or effect radius in metres, measured from the center.
 * @param playerOnly Candidate ownership filter restricting the query to the player.
 * @returns Checks for bullets in a spherical region with an optional ownership filter.
 */
declare function IsBulletInArea(center: Place, radius: number, playerOnly: boolean): boolean;
/**
 * Checks whether the specified script camera is active.
 * @param cam Integer camera handle returned by CreateCamera.
 * @returns true if the specified script camera is active, otherwise false.
 */
declare function IsCamActive(cam: Cam): boolean;
/**
 * Checks whether a camera data dictionary has finished loading.
 * @param dictHash 32-bit name hash of the camera data dictionary. Use the same identifier for load, test and release.
 * @returns True if a camera data dictionary has finished loading.
 */
declare function IsCamDataDictLoaded(dictHash: Hash): boolean;
/**
 * Checks whether a scripted camera is interpolating.
 * @param camera Live scripted camera handle obtained from camera creation.
 * @returns True if a scripted camera is interpolating.
 */
declare function IsCamInterpolating(camera: Cam): boolean;
/**
 * Checks whether the specified script camera is rendering the view.
 * @param cam Integer camera handle returned by CreateCamera.
 * @returns true if the specified script camera is rendering the view, otherwise false.
 */
declare function IsCamRendering(cam: Cam): boolean;
/**
 * Checks whether a scripted camera has an active shake.
 * @param camera Live scripted camera handle obtained from camera creation.
 * @returns True if a scripted camera has an active shake.
 */
declare function IsCamShaking(camera: Cam): boolean;
/**
 * Tests whether a camera-data dictionary key occurs in the current registry.
 * @param dictionaryKey Key of the camera data dictionary to look up.
 * @returns The outcome of the test described here.
 */
declare function IsCameraDataDictRequested(dictionaryKey: Hash): boolean;
/**
 * Tells whether the cinematic camera of the game is showing the view.
 * @returns true when the cinematic camera shows the view, otherwise false.
 */
declare function IsCinematicCamRendering(): boolean;
/**
 * Checks whether the cinematic camera is shaking.
 * @returns Checks whether the cinematic camera is shaking.
 */
declare function IsCinematicCamShaking(): boolean;
/**
 * Returns whether the game clock is paused.
 * @returns Reads a shared clock-state flag used during pause and time-advance operations.
 */
declare function IsClockPaused(): boolean;
/**
 * Checks whether the collision geometry at a world point is classified as outdoors.
 * @param position World-space location as x, y and z in metres.
 * @returns True if the collision geometry at a world point is classified as outdoors, otherwise false.
 */
declare function IsCollisionMarkedOutside(position: Place): boolean;
/**
 * Checks for the up-to-down transition of an input action on the current frame.
 * @param controlGroup Input group identifier. Groups 0 and 2 occur in input queries. Seen in the game: 0, 2.
 * @param actionHash 32-bit identifier of the input action to query or bind. Seen in the game: 0x1C698089, INPUT_GAME_MENU_DOWN (0x4403F97F), INPUT_GAME_MENU_RIGHT (0x65F9EC5B), INPUT_GAME_MENU_UP (0x911CB09E), 0xA8F6DE66, INPUT_GAME_MENU_LEFT (0xAD7FCC5B), 0xD04E9FE2.
 * @returns True on the frame the input becomes pressed.
 */
declare function IsControlJustPressed(controlGroup: number, actionHash: Hash): boolean;
/**
 * Tests the release transition of an input action.
 * @param controlGroup Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route.
 * @param controlHash Input action name or its 32-bit hash, for example input_look_lr for the horizontal look axis.
 * @returns True on the transition from pressed to released.
 */
declare function IsControlJustReleased(controlGroup: number, controlHash: Hash): boolean;
/**
 * Checks whether an input action is held in a control group.
 * @param controlGroup Input group identifier. Groups 0 and 2 occur in input queries. Seen in the game: 0, 2.
 * @param actionHash 32-bit identifier of the input action to query or bind. Seen in the game: 0xB7BF12D, INPUT_GAME_MENU_CANCEL (0x308588E6), INPUT_GAME_MENU_DOWN (0x4403F97F), 0x53296B75, 0x5B9FD4E2, 0x65D24C98, 0x6E1F639B, 0x771D6E13, INPUT_FRONTEND_NAV_DOWN (0x78114AB3), 0x8A81C00C, INPUT_GAME_MENU_TAB_RIGHT_SECONDARY (0x8CC9CD42), INPUT_FRONTEND_NAV_UP (0x8CFFE0A1).
 * @returns True if an input action is held in a control group.
 */
declare function IsControlPressed(controlGroup: number, actionHash: Hash): boolean;
/**
 * Tests the current released state of an input action.
 * @param controlGroup Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route.
 * @param controlHash Input action name or its 32-bit hash, for example input_look_lr for the horizontal look axis.
 * @returns True while the action is released.
 */
declare function IsControlReleased(controlGroup: number, controlHash: Hash): boolean;
/**
 * Checks whether a cutscene is playing.
 * @returns true if a cutscene is playing, otherwise false.
 */
declare function IsCutscenePlaying(): boolean;
/**
 * Like IsControlJustPressed, even when the control is disabled.
 * @param group The control group: 0 for the player, 2 for the menus.
 * @param control The control, by its name.
 * @returns true when the control has just been pressed.
 */
declare function IsDisabledControlJustPressed(group: number, control: Hash): boolean;
/**
 * Like IsControlJustReleased, even when the control is disabled.
 * @param group The control group: 0 for the player, 2 for the menus.
 * @param control The control, by its name.
 * @returns true when the control has just been released.
 */
declare function IsDisabledControlJustReleased(group: number, control: Hash): boolean;
/**
 * Like IsControlPressed, even when the control is disabled.
 * @param group The control group: 0 for the player, 2 for the menus.
 * @param control The control, by its name.
 * @returns true when the control is held down.
 */
declare function IsDisabledControlPressed(group: number, control: Hash): boolean;
/**
 * Like IsControlReleased, even when the control is disabled.
 * @param group The control group: 0 for the player, 2 for the menus.
 * @param control The control, by its name.
 * @returns true when the control is up.
 */
declare function IsDisabledControlReleased(group: number, control: Hash): boolean;
/**
 * Tests a door action using a single flag mask.
 * @param doorId Full 64-bit door ID.
 * @param actionFlag 64-bit mask for one action.
 * @returns Tests a door action using a single flag mask.
 */
declare function IsDoorActionFlagEnabled(doorId: number | string, actionFlag: number | string): boolean;
/**
 * Tests whether the door's opening magnitude is below its closed threshold.
 * @param doorId 64-bit identifier for a door-system entry. Preserve the identifier returned by the door lookup.
 * @returns True if the door's opening magnitude is below its closed threshold.
 */
declare function IsDoorClosed(doorId: number | string): boolean;
/**
 * Checks whether absolute door travel reaches at least one minus the tolerance.
 * @param doorId Identifies the door being tested.
 * @param tolerance Dimensionless margin subtracted from 1. Which values are valid is not known yet.
 * @returns True when the absolute travel is at least 1 minus tolerance. A missing door returns false.
 */
declare function IsDoorFullyOpenWithinTolerance(doorId: number | string, tolerance: number): boolean;
/**
 * Checks only whether the supplied ID is nonzero. A missing door may still return true.
 * @param doorId 64-bit door ID obtained by resolving its hash.
 * @returns Checks only whether the supplied ID is nonzero. A missing door may still return true.
 */
declare function IsDoorIdNonZero(doorId: number | string): boolean;
/**
 * Says whether a door of the map is locked.
 * @param door The door: doors.md has the 3,570 of the map, and GetDoors those around a place.
 * @returns true if a script locked it, or, on a client, if the game locks it by itself and the player is near. false otherwise.
 */
declare function IsDoorLocked(door: Hash): boolean;
/**
 * Identifies which side of a shared script is running.
 * @returns true on the server and false on the client.
 */
declare function IsDuplicityVersion(): boolean;
/**
 * Tests whether the entity is managed as a mission entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the entity is managed as a mission entity.
 */
declare function IsEntityAMissionEntity(entity: Entity): boolean;
/**
 * Checks whether the entity is a ped.
 * @param entity World entity to inspect or modify.
 * @returns true if the entity is a ped, otherwise false.
 */
declare function IsEntityAPed(entity: Entity): boolean;
/**
 * Checks whether the entity is a vehicle.
 * @param entity World entity to inspect or modify.
 * @returns true if the entity is a vehicle, otherwise false.
 */
declare function IsEntityAVehicle(entity: Entity): boolean;
/**
 * Tests whether the entity belongs to the object class.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the entity belongs to the object class.
 */
declare function IsEntityAnObject(entity: Entity): boolean;
/**
 * Tests a relation between two entities using a component of the first and an identifier from the second.
 * @param entity Entity to resolve.
 * @param otherEntity Live entity reference. Its subtype is not confirmed yet.
 * @returns True when the documented test succeeds, otherwise false.
 */
declare function IsEntityAssociatedWithEntity(entity: Entity, otherEntity: Entity): boolean;
/**
 * Tests whether the entity lies within the tolerances around the given position.
 * @param entity Current handle of the world entity to inspect or change.
 * @param position World position in metres, ordered x, y, z.
 * @param halfExtents Nonnegative x, y and z tolerances in metres, subtracted from and added to the centre.
 * @param drawArea Additional area-test switch. The debug display effect is unverified.
 * @param includeZ True includes height in the area check. False selects the planar variant.
 * @param transportMode Ped transport-state filter. Modes 1 and 2 select opposite states. Use 0 for no transport filter.
 * @returns True if the entity lies within the tolerances around the given position.
 */
declare function IsEntityAtCoord(entity: Entity, position: Place, halfExtents: Place, drawArea: boolean, includeZ: boolean, transportMode: number): boolean;
/**
 * Tests whether the entity lies within the tolerances around the target entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @param target Handle of the target entity.
 * @param halfExtents Nonnegative x, y and z tolerances in metres, subtracted from and added to the centre.
 * @param drawArea Additional area-test switch. The debug display effect is unverified.
 * @param includeZ True includes height in the area check. False selects the planar variant.
 * @param transportMode Ped transport-state filter. Modes 1 and 2 select opposite states. Use 0 for no transport filter.
 * @returns True if the entity lies within the tolerances around the target entity.
 */
declare function IsEntityAtEntity(entity: Entity, target: Entity, halfExtents: Place, drawArea: boolean, includeZ: boolean, transportMode: number): boolean;
/**
 * Tests whether the entity has an attachment parent.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the entity has an attachment parent.
 */
declare function IsEntityAttached(entity: Entity): boolean;
/**
 * Tests whether the attachment parent is an object.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the attachment parent is an object.
 */
declare function IsEntityAttachedToAnyObject(entity: Entity): boolean;
/**
 * Tests whether the attachment parent is a ped.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the attachment parent is a ped.
 */
declare function IsEntityAttachedToAnyPed(entity: Entity): boolean;
/**
 * Tests whether the attachment parent is a vehicle.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the attachment parent is a vehicle.
 */
declare function IsEntityAttachedToAnyVehicle(entity: Entity): boolean;
/**
 * Tests whether the child is attached to the specified parent.
 * @param child Handle of the entity mounted on the parent.
 * @param parent Handle of the entity that carries the child.
 * @returns True if the child is attached to the specified parent.
 */
declare function IsEntityAttachedToEntity(child: Entity, parent: Entity): boolean;
/**
 * Checks whether an entity is registered as taking fire damage.
 * @param entity Existing world entity whose fire state is being inspected or changed.
 * @returns true when the entity has a matching fire-damage entry.
 */
declare function IsEntityBeingDamagedByFire(entity: Entity): boolean;
/**
 * Checks whether the fire system marks an entity as consumed.
 * @param entity Existing world entity whose fire state is being inspected or changed.
 * @returns true when the entity's fire entry has a consumed-state flag.
 */
declare function IsEntityConsumedByFire(entity: Entity): boolean;
/**
 * Checks whether the entity is dead or destroyed.
 * @param entity World entity to inspect or modify.
 * @returns true if the entity is dead or destroyed, otherwise false.
 */
declare function IsEntityDead(entity: Entity): boolean;
/**
 * Tests whether the entity's position is frozen.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the entity's position is frozen.
 */
declare function IsEntityFrozen(entity: Entity): boolean;
/**
 * Tests whether the entity has been fully looted.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the entity has been fully looted.
 */
declare function IsEntityFullyLooted(entity: Entity): boolean;
/**
 * Tests whether the entity is airborne.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the entity is airborne.
 */
declare function IsEntityInAir(entity: Entity): boolean;
/**
 * Tests whether the entity lies inside the box between the two world corners.
 * @param entity Current handle of the world entity to inspect or change.
 * @param firstCorner One of the two opposite corners of the world-space box, in metres.
 * @param secondCorner One of the two opposite corners of the world-space box, in metres.
 * @param drawArea Additional area-test switch. The debug display effect is unverified.
 * @param includeZ True includes height in the area check. False selects the planar variant.
 * @param transportMode Ped transport-state filter. Modes 1 and 2 select opposite states. Use 0 for no transport filter.
 * @returns True if the entity lies inside the box between the two world corners.
 */
declare function IsEntityInArea(entity: Entity, firstCorner: Place, secondCorner: Place, drawArea: boolean, includeZ: boolean, transportMode: number): boolean;
/**
 * Checks whether an entity belongs to a player targeting list. It can contain several entities.
 * @param player Local player index. Use 0. Only the low byte is read.
 * @param target Live target entity.
 * @returns Checks whether an entity belongs to a player targeting list. It can contain several entities.
 */
declare function IsEntityInPlayerTargetingList(player: number, target: Entity): boolean;
/**
 * Tests whether the entity is in water.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the entity is in water.
 */
declare function IsEntityInWater(entity: Entity): boolean;
/**
 * Checks whether the target is in the supported object's direct link list.
 * @param linkOwner Entity whose links are being queried or changed.
 * @param target Live target entity.
 * @returns Checks whether the target is in the supported object's direct link list.
 */
declare function IsEntityLinkedToObject(linkOwner: Entity, target: Entity): boolean;
/**
 * Checks whether the entity appears in its attachment parent's list.
 * @param entity Live entity handle.
 * @returns Checks whether the entity appears in its attachment parent's list.
 */
declare function IsEntityListedByAttachmentParent(entity: Entity): boolean;
/**
 * Tests whether the visibility system considers the entity occluded.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the visibility system considers the entity occluded.
 */
declare function IsEntityOccluded(entity: Entity): boolean;
/**
 * Checks whether an existing world entity is burning.
 * @param entity Existing world entity whose fire state is being inspected or changed.
 * @returns true when the entity is burning.
 */
declare function IsEntityOnFire(entity: Entity): boolean;
/**
 * Tests whether the entity is reported on screen.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the entity is reported on screen.
 */
declare function IsEntityOnScreen(entity: Entity): boolean;
/**
 * Tests whether the entity is on a train track.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the entity is on a train track.
 */
declare function IsEntityOnTrainTrack(entity: Entity): boolean;
/**
 * Tests whether the entity is playing the specified animation clip.
 * @param entity Current handle of the world entity to inspect or change.
 * @param animDict 32-bit identifier of the animation dictionary or its clip, respectively. Use a matching pair.
 * @param clip 32-bit identifier of the animation dictionary or its clip, respectively. Use a matching pair.
 * @param animFlags Playback search mask. Bit 0 enables checking the two supported task branches. Seen in the game: 1.
 * @returns True if the entity is playing the specified animation clip.
 */
declare function IsEntityPlayingAnim(entity: Entity, animDict: Hash, clip: Hash, animFlags: number): boolean;
/**
 * Tests whether the entity is playing an animation scene matching the supplied filter.
 * @param entity World entity being inspected or acted on. Use a current entity handle.
 * @param sceneFlags For a ped, combine the checks selected by 1, 2, 4, 8 and 16. Use 31 to select all five. Individual check names are not confirmed yet. Examples include 31, 1.
 * @param sceneRef Optional scene filter. An empty reference accepts any assigned scene. A supplied reference can match the scene or an ancestor. The reference type is provisional.
 * @returns True when the scene test matches.
 */
declare function IsEntityPlayingAnimScene(entity: Entity, sceneFlags: number, sceneRef: Entity): boolean;
/**
 * Tests whether the entity is static.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the entity is static.
 */
declare function IsEntityStatic(entity: Entity): boolean;
/**
 * Tests whether the entities are touching.
 * @param entity Current handle of the world entity to inspect or change.
 * @param otherEntity Handle of the second entity in the pair.
 * @returns True if the entities are touching.
 */
declare function IsEntityTouchingEntity(entity: Entity, otherEntity: Entity): boolean;
/**
 * Tests whether the entity is touching an instance of the requested model.
 * @param entity Current handle of the world entity to inspect or change.
 * @param modelId Model name, or its hash (GetHashKey).
 * @returns True if the entity is touching an instance of the requested model.
 */
declare function IsEntityTouchingModel(entity: Entity, modelId: Hash): boolean;
/**
 * Tests whether the entity's up axis lies within the requested tilt from vertical.
 * @param entity Current handle of the world entity to inspect or change.
 * @param maxTilt Tilt tolerance in degrees. The vertical component is compared with the greater of zero and the cosine of this angle. Seen in the game: 90.
 * @returns True if the entity's up axis lies within the requested tilt from vertical.
 */
declare function IsEntityUpright(entity: Entity, maxTilt: number): boolean;
/**
 * Tests whether the entity's orientation meets the upside-down threshold.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the entity's orientation meets the upside-down threshold.
 */
declare function IsEntityUpsideDown(entity: Entity): boolean;
/**
 * Checks whether the estimated visible share of the entity exceeds the threshold. Visibility tracking must have produced data.
 * @param entity World entity reference.
 * @param threshold Visibility threshold in percent. The observed comparison is strict.
 * @returns Boolean result of the operation.
 */
declare function IsEntityVisibilityAboveThreshold(entity: Entity, threshold: number): boolean;
/**
 * Tests whether the entity is flagged as visible.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the entity is flagged as visible.
 */
declare function IsEntityVisible(entity: Entity): boolean;
/**
 * Tests whether the entity is visible to the script.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the entity is visible to the script.
 */
declare function IsEntityVisibleToScript(entity: Entity): boolean;
/**
 * Tests whether the entity is waiting for world collision data.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the entity is waiting for world collision data.
 */
declare function IsEntityWaitingForWorldCollision(entity: Entity): boolean;
/**
 * Checks whether the ped's entry point for a vehicle seat is clear.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param seatIndex Seat relative to the driver. -1 selects the driver and 0 the first passenger. Available seats depend on the model. Seen in the game: -1.
 * @param checkSide Side check option. Its exact effect is not confirmed yet.
 * @param onEnter Likely selects the entry check.
 * @returns true if the ped's entry point for a vehicle seat is clear, otherwise false.
 */
declare function IsEntryPointForSeatClear(ped: Ped, vehicle: Vehicle, seatIndex: number, checkSide: boolean, onEnter: boolean): boolean;
/**
 * Checks for an active explosion whose centre lies in the box.
 * @param filterType Explosion type to match. -1 matches all types. This query accepts 0 through 67 for a specific type and returns false outside -1 through 67.
 * @param cornerA First corner of an axis-aligned world box, in metres. The corners can be supplied in either order.
 * @param cornerB Opposite corner in world metres. The test includes the box faces.
 * @returns true when an active matching explosion is inside the box.
 */
declare function IsExplosionActiveInArea(filterType: number, cornerA: Place, cornerB: Place): boolean;
/**
 * Checks for a recorded explosion whose centre lies in the box.
 * @param filterType Explosion type to match. -1 matches all types. This query accepts 0 through 67 for a specific type and returns false outside -1 through 67.
 * @param cornerA First corner of an axis-aligned world box, in metres. The corners can be supplied in either order.
 * @param cornerB Opposite corner in world metres. The test includes the box faces.
 * @returns true when a matching explosion record lies inside the box.
 */
declare function IsExplosionInArea(filterType: number, cornerA: Place, cornerB: Place): boolean;
/**
 * Checks for an explosion whose centre lies within the search sphere.
 * @param filterType Explosion type to match. -1 matches all types. This query accepts 0 through 67 for a specific type and returns false outside -1 through 67.
 * @param position World coordinates in metres, in x, y, z order.
 * @param radius Search distance from the centre in world metres. Use a nonnegative radius.
 * @returns true when the sphere contains a matching explosion centre.
 */
declare function IsExplosionInSphere(filterType: number, position: Place, radius: number): boolean;
/**
 * Checks for an explosion inside an existing scripted volume.
 * @param volumeType Explosion type to match, or -1 for any type. The supported named types are not confirmed yet.
 * @param volume Existing scripted volume handle whose shape defines the search region.
 * @returns true when a matching explosion is contained in the volume.
 */
declare function IsExplosionInVolume(volumeType: number, volume: number): boolean;
/**
 * Checks whether the center of a matching explosion lies inside the volume shape.
 * @param explosionType Explosion type, minus one for all. Stay between minus one and 67.
 * @param volumeId Existing volume ID.
 * @returns Checks whether the center of a matching explosion lies inside the volume shape.
 */
declare function IsExplosionInVolumeShape(explosionType: number, volumeId: number): boolean;
/**
 * Checks whether the volume contains an active fire. The option applies an extra filter.
 * @param volumeId Existing volume ID.
 * @param strict True to exclude an extra category of active fires, false to include them all.
 * @returns Checks whether the volume contains an active fire. The option applies an extra filter.
 */
declare function IsFireInVolume(volumeId: number, strict: boolean): boolean;
/**
 * Checks whether the first-person aiming camera is active.
 * @returns True if the first-person aiming camera is active.
 */
declare function IsFirstPersonAimCamActive(): boolean;
/**
 * Checks whether the effective view is first person.
 * @param option1 Additional option. Its gameplay effect remains unknown. Default is true.
 * @param option2 Additional option. Its gameplay effect remains unknown. Default is false.
 * @param option3 Additional option. Its gameplay effect remains unknown. Default is false.
 * @returns true if the effective view is first person, otherwise false.
 */
declare function IsFirstPersonCameraActive(option1?: boolean, option2?: boolean, option3?: boolean): boolean;
/**
 * Tests whether the supplied game timestamp is strictly earlier than the current game timestamp.
 * @param timestamp Game timestamp to compare with the current game time.
 * @returns True if the supplied game timestamp is strictly earlier than the current game timestamp.
 */
declare function IsGameTimestampInPast(timestamp: number): boolean;
/**
 * Checks whether the gameplay camera is looking behind the player.
 * @returns True if the gameplay camera is looking behind the player.
 */
declare function IsGameplayCamLookingBehind(): boolean;
/**
 * Checks whether the gameplay camera is rendering the view.
 * @returns true if the gameplay camera is rendering the view, otherwise false.
 */
declare function IsGameplayCamRendering(): boolean;
/**
 * Checks whether the gameplay camera is shaking.
 * @returns True if the gameplay camera is shaking.
 */
declare function IsGameplayCamShaking(): boolean;
/**
 * Checks the guard's investigation state, optionally accepting an additional flagged state.
 * @param ped Character whose state or task is being inspected or changed.
 * @param includeFlagged True accepts an additional guard-state flag before consulting the investigation task.
 * @returns True if the matching investigation state is active.
 */
declare function IsGuardPedInvestigating(ped: Ped, includeFlagged: boolean): boolean;
/**
 * Returns true when the interface manager's signed count is below one.
 * @returns True when the documented test succeeds, otherwise false.
 */
declare function IsHudCounterNonPositive(): boolean;
/**
 * Checks whether the gameplay camera currently uses the requested view mode.
 * @param mode Gameplay camera view mode, 0, 1 or 2. A scripted override can affect the effective view.
 * @returns true if the gameplay camera currently uses the requested view mode, otherwise false.
 */
declare function IsInGameplayCamViewMode(mode: number): boolean;
/**
 * Tests whether the incident exists. An additional state check applies when the switch is false.
 * @param incident Identifier of an existing game incident.
 * @param skipStateCheck True skips the secondary incident-state rejection. False applies that check. Seen in the game: false, true.
 * @returns True if the incident resolves and passes the selected state check.
 */
declare function IsIncidentValid(incident: number, skipStateCheck: boolean): boolean;
/**
 * Checks whether the immediate ped population fill operation has finished.
 * @returns true if the immediate ped population fill operation has finished, otherwise false.
 */
declare function IsInstantlyFillPedPopulationFinished(): boolean;
/**
 * Checks whether the specified interior entity set is active.
 * @param interior Identifier returned by an interior lookup.
 * @param setHash Name key of an entity set defined for this interior.
 * @returns True if the specified interior entity set is active, otherwise false.
 */
declare function IsInteriorEntitySetActive(interior: number, setHash: Hash): boolean;
/**
 * Checks whether activation of this entity set is blocked in the interior.
 * @param interiorId Valid handle of a currently loaded interior.
 * @param setKey Key of the entity set to check for an activation block.
 * @returns The outcome of the test described here.
 */
declare function IsInteriorEntitySetBlocked(interiorId: number, setKey: Hash): boolean;
/**
 * Checks whether the entity set is defined in the specified interior.
 * @param interior Identifier returned by an interior lookup.
 * @param setHash Name key of an entity set defined for this interior.
 * @returns True if the entity set is defined in the specified interior, otherwise false.
 */
declare function IsInteriorEntitySetValid(interior: number, setHash: Hash): boolean;
/**
 * Says whether the game has loaded an interior: it does when the player comes near.
 * @param interior Identifier returned by an interior lookup.
 * @returns True if the specified interior is ready for use, otherwise false.
 */
declare function IsInteriorReady(interior: number): boolean;
/**
 * Checks whether the rendered view is interpolating away from scripted cameras.
 * @returns True if the rendered view is interpolating away from scripted cameras.
 */
declare function IsInterpolatingFromScriptCams(): boolean;
/**
 * Checks whether the rendered view is interpolating toward scripted cameras.
 * @returns True if the rendered view is interpolating toward scripted cameras.
 */
declare function IsInterpolatingToScriptCams(): boolean;
/**
 * Tells whether a layer of the world is in place, by its name.
 * @param name Name of the layer in the game files, such as 'lo_rtrk_track_basic_loop'
 * @returns true when the layer is in place, otherwise false.
 */
declare function IsIplActive(name: string): boolean;
/**
 * Tells whether a layer of the world is in place.
 * @param iplId The 64-bit identifier of the layer, as text: '0xE527E53C6FD1A159'.
 * @returns true when the layer is in place, otherwise false.
 */
declare function IsIplActiveHash(iplId: number | string): boolean;
/**
 * Checks whether an item-set handle still resolves.
 * @param itemSet Live set handle returned by CreateItemSet. Only destroy or clear a set you own.
 * @returns True if the handle resolves to a live item set.
 */
declare function IsItemSetValid(itemSet: number): boolean;
/**
 * Checks whether the vehicle is classified as a law-enforcement vehicle.
 * @param vehicle Live vehicle whose component or surface the operation accesses.
 * @returns True for a vehicle classified as law enforcement.
 */
declare function IsLawEnforcementVehicle(vehicle: Vehicle): boolean;
/**
 * Checks whether the selected law incident exists for the player.
 * @param playerPed Current player character, normally PlayerPedId().
 * @param incidentKey Law incident lookup key for this player. Zero selects the current entry.
 * @param includeFiltered True also accepts an incident normally excluded by the status filter. False applies the filter.
 * @returns True if the selected incident passes the requested status filter.
 */
declare function IsLawIncidentActive(playerPed: Ped, incidentKey: number, includeFiltered: boolean): boolean;
/**
 * Reports whether a scene streaming request is active.
 * @returns True if a scene streaming request is active, otherwise false.
 */
declare function IsLoadSceneActive(): boolean;
/**
 * Reports whether the requested scene has finished loading.
 * @returns True if the requested scene has finished loading, otherwise false.
 */
declare function IsLoadSceneLoaded(): boolean;
/**
 * Reads the active look-inversion setting.
 * @returns True when the active look setting uses inversion.
 */
declare function IsLookInverted(): boolean;
/**
 * Tests whether the map pin has reached the state in which its entity can be retrieved.
 * @param pin Integer pin returned by PinMapEntity or PinClosestMapEntity. Keep it until release.
 * @returns True if the map pin has reached the state in which its entity can be retrieved.
 */
declare function IsMapEntityPinned(pin: number): boolean;
/**
 * Checks whether the mission news story has been unlocked.
 * @param newsStory Identifier of the mission news story to inspect or unlock.
 * @returns True if the mission news story has been unlocked, otherwise false.
 */
declare function IsMissionNewsStoryUnlocked(newsStory: number): boolean;
/**
 * Checks membership in the ped catalogue.
 * @param model Model name or signed/unsigned 32-bit hash from the appropriate catalogue.
 * @returns true if the model is a catalogue ped.
 */
declare function IsModelAPed(model: Hash): boolean;
/**
 * Tests whether the model represents a ped.
 * @param modelId Model name, or its hash (GetHashKey).
 * @returns True if the model represents a ped, otherwise false.
 */
declare function IsModelAPed(modelId: Hash): boolean;
/**
 * Checks membership in the vehicle catalogue.
 * @param model Model name or signed/unsigned 32-bit hash from the appropriate catalogue.
 * @returns true if the model is a catalogue vehicle.
 */
declare function IsModelAVehicle(model: Hash): boolean;
/**
 * Checks whether a model identifier describes a vehicle.
 * @param modelId Model name, or its hash (GetHashKey).
 * @returns True if a model identifier describes a vehicle, otherwise false.
 */
declare function IsModelAVehicle(modelId: Hash): boolean;
/**
 * Checks whether the model represents a world object.
 * @param modelId Model name, or its hash (GetHashKey).
 * @returns True if the model represents a world object, otherwise false.
 */
declare function IsModelAnObject(modelId: Hash): boolean;
/**
 * Checks model availability using the same lookup as IsModelValid.
 * @param model Model name or signed/unsigned 32-bit hash from the appropriate catalogue.
 * @returns true for a recognized model, otherwise false.
 */
declare function IsModelInCdimage(model: Hash): boolean;
/**
 * Checks whether the model is registered in the game's streaming data.
 * @param modelId Model name, or its hash (GetHashKey).
 * @returns True if the model is registered in the game's streaming data, otherwise false.
 */
declare function IsModelInCdimage(modelId: Hash): boolean;
/**
 * Tests whether the game recognizes a model.
 * @param model Model name or signed/unsigned 32-bit hash from the appropriate catalogue.
 * @returns true for a recognized model, otherwise false.
 */
declare function IsModelValid(model: Hash): boolean;
/**
 * Tests whether a model identifier resolves to a model definition.
 * @param modelId Model name, or its hash (GetHashKey).
 * @returns True if a model identifier resolves to a model definition, otherwise false.
 */
declare function IsModelValid(modelId: Hash): boolean;
/**
 * Checks whether a key resolves to a valid model.
 * @param key Key of the record that identifies the model.
 * @returns The outcome of the test described here.
 */
declare function IsModelValidByKey(key: number): boolean;
/**
 * Tests whether a movement blend ratio lies in the running band.
 * @param moveBlendRatio Gait blend ratio. Running covers [1.501, 2.001).
 * @returns true when the operation reports success, otherwise false.
 */
declare function IsMoveBlendRatioRunning(moveBlendRatio: number): boolean;
/**
 * Tests whether a movement blend ratio reaches the sprint threshold.
 * @param moveBlendRatio Gait blend ratio. Sprinting starts at 2.001 inclusive.
 * @returns true when the operation reports success, otherwise false.
 */
declare function IsMoveBlendRatioSprinting(moveBlendRatio: number): boolean;
/**
 * Checks whether the music manager reports active playback.
 * @returns Checks whether the music manager reports active playback.
 */
declare function IsMusicPlaying(): boolean;
/**
 * Checks navigation mesh coverage between two world-space bounds.
 * @param lowerCorner Corner defining one extreme of the world-space query box.
 * @param upperCorner Corner defining one extreme of the world-space query box.
 * @returns Checks navigation mesh coverage between two world-space bounds.
 */
declare function IsNavmeshLoadedInArea(lowerCorner: Place, upperCorner: Place): boolean;
/**
 * Reads this resource's keep-input flag.
 * @returns true if this resource asked to keep gameplay input.
 */
declare function IsNuiFocusKeepingInput(): boolean;
/**
 * Reads the focus flag last set by this resource.
 * @returns true if this resource requested keyboard focus.
 */
declare function IsNuiFocused(): boolean;
/**
 * Tells whether the player has opened the pause menu: hide your interface, keep your own menu closed.
 * @returns true while the pause menu of the game is open.
 */
declare function IsPauseMenuActive(): boolean;
/**
 * Checks whether the ped is classified as a police officer.
 * @param ped Character whose state or task is being inspected or changed.
 * @returns True for a ped classified as a police officer.
 */
declare function IsPedACop(ped: Ped): boolean;
/**
 * Checks whether the ped is a player character.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true for a player-controlled ped.
 */
declare function IsPedAPlayer(ped: Ped): boolean;
/**
 * Tests whether the ped is active under the selected set of activity checks.
 * @param ped Character whose state or task is being inspected or changed.
 * @param activityFlags Mask selecting activity checks. Bits 0, 1, 2 and 10 affect the predicate. One known mask is 1026.
 * @returns True when the requested ped activity filters pass.
 */
declare function IsPedActive(ped: Ped, activityFlags: number): boolean;
/**
 * Checks whether the ped is active in a scenario.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param scenarioFilter Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @returns true if the ped is active in a scenario, otherwise false.
 */
declare function IsPedActiveInScenario(ped: Ped, scenarioFilter: boolean): boolean;
/**
 * Always returns false in this version, even while aiming from cover.
 * @returns Always false on this version.
 */
declare function IsPedAimingFromCover(): boolean;
/**
 * Checks whether the ped is armed in one of the selected weapon classes.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param weaponFlags Weapon class bitmask. 7 selects all three tested classes. Individual bits are not confirmed yet.
 * @returns true if the ped is armed in one of the selected weapon classes, otherwise false.
 */
declare function IsPedArmed(ped: Ped, weaponFlags: number): boolean;
/**
 * Checks whether the ped is arresting another character.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @returns true if the ped is arresting another character, otherwise false.
 */
declare function IsPedArrestingAnyPed(ped: Ped): boolean;
/**
 * Checks whether another ped is pulling this ped out of a vehicle.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if another ped is pulling this ped out of a vehicle, otherwise false.
 */
declare function IsPedBeingJacked(ped: Ped): boolean;
/**
 * Checks whether the ped is the victim of a stealth kill.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is the victim of a stealth kill, otherwise false.
 */
declare function IsPedBeingStealthKilled(ped: Ped): boolean;
/**
 * Checks whether the ped is being stunned, optionally filtering by weapon.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param weaponHash Weapon identifier. For a stun query, zero is used without a specific weapon. Seen in the game: 0x00000000.
 * @returns true if the ped is being stunned, optionally filtering by weapon, otherwise false.
 */
declare function IsPedBeingStunned(ped: Ped, weaponHash: Hash): boolean;
/**
 * Checks whether the ped is carrying something. Returns false if the entity cannot be found.
 * @param ped Carrier to check, usually a ped.
 * @returns Boolean. Tests a property of a resolved dynamic entity.
 */
declare function IsPedCarryingSomething(ped: Ped): boolean;
/**
 * Checks for a matching weapon instance in the character's inventory.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @param weaponHash Weapon definition name or hash, for example weaponspec_autorifle_special_default.
 * @returns true if the inventory lookup finds a matching weapon.
 */
declare function IsPedCarryingWeapon(ped: Ped, weaponHash: Hash): boolean;
/**
 * Checks whether the ped is climbing.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is climbing, otherwise false.
 */
declare function IsPedClimbing(ped: Ped): boolean;
/**
 * Checks whether the ped is climbing a ladder.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is climbing a ladder, otherwise false.
 */
declare function IsPedClimbingLadder(ped: Ped): boolean;
/**
 * Returns false on this version, including for a valid ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns Always false on this version.
 */
declare function IsPedCowering(ped: Ped): boolean;
/**
 * Checks whether the ped is handcuffed.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @returns true if the ped is handcuffed, otherwise false.
 */
declare function IsPedCuffed(ped: Ped): boolean;
/**
 * Checks whether the current primary weapon is holstered.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @returns true when the primary weapon's holstered flag is set.
 */
declare function IsPedCurrentWeaponHolstered(ped: Ped): boolean;
/**
 * Checks death or the dying state. A ped that does not exist counts as dead.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is dead, dying or no longer resolves to a ped.
 */
declare function IsPedDeadOrDying(ped: Ped): boolean;
/**
 * Checks whether a defensive area is active for the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param areaOption Additional area switch. What each state does is not known yet.
 * @returns true if a defensive area is active for the ped, otherwise false.
 */
declare function IsPedDefensiveAreaActive(ped: Ped, areaOption?: boolean): boolean;
/**
 * Checks whether the ped is diving.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is diving, otherwise false.
 */
declare function IsPedDiving(ped: Ped): boolean;
/**
 * Checks whether a drive-by task is active, including between shots.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is shooting from a vehicle, otherwise false.
 */
declare function IsPedDoingDriveby(ped: Ped): boolean;
/**
 * Checks whether the ped is intoxicated.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is intoxicated, otherwise false.
 */
declare function IsPedDrunk(ped: Ped): boolean;
/**
 * Checks whether the ped is entering a form of transport.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is entering a form of transport, otherwise false.
 */
declare function IsPedEnteringAnyTransport(ped: Ped): boolean;
/**
 * Checks whether the ped is entering the specified transport, with an optional task-state check.
 * @param ped Character whose state or task is being inspected or changed.
 * @param transport Live transport entity whose seats or configuration are being used.
 * @param requireEntryTask True requires one of the ped's entry-task states to match before checking the target transport.
 * @returns True when the entry and target checks pass.
 */
declare function IsPedEnteringTransport(ped: Ped, transport: Entity, requireEntryTask: boolean): boolean;
/**
 * Checks for an evasive dive and writes the entity being evaded.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns active (boolean) - True while the ped dives out of the way of something, otherwise false. ; outEntity (Entity) - Entity being avoided if known, otherwise zero.
 */
declare function IsPedEvasiveDiving(ped: Ped): [boolean, Entity];
/**
 * Checks whether the ped is leaving a scenario.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param scenarioFilter Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @returns true if the ped is leaving a scenario, otherwise false.
 */
declare function IsPedExitingScenario(ped: Ped, scenarioFilter: boolean): boolean;
/**
 * Checks the ped's exit task state after validating the ped and transport.
 * @param ped Character whose state or task is being inspected or changed.
 * @param transport Live transport entity whose seats or configuration are being used.
 * @returns True when the checked exit-task state is active.
 */
declare function IsPedExitingTransport(ped: Ped, transport: Entity): boolean;
/**
 * Checks whether the horizontal bearing to the other ped lies within the angular tolerance.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param targetPed Other ped involved in the operation.
 * @param angle Horizontal angular tolerance in degrees. 180 covers a half-turn. Seen in the game: 30, 45, 60, 90, 180.
 * @returns true if the horizontal bearing to the other ped lies within the angular tolerance, otherwise false.
 */
declare function IsPedFacingPed(ped: Ped, targetPed: Ped, angle: number): boolean;
/**
 * Checks whether the ped is falling.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is falling, otherwise false.
 */
declare function IsPedFalling(ped: Ped): boolean;
/**
 * Checks whether the ped is toppling over.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is toppling over, otherwise false.
 */
declare function IsPedFallingOver(ped: Ped): boolean;
/**
 * Checks whether the ped is fatally injured.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is fatally injured, otherwise false.
 */
declare function IsPedFatallyInjured(ped: Ped): boolean;
/**
 * Checks whether the ped is fleeing.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is fleeing, otherwise false.
 */
declare function IsPedFleeing(ped: Ped): boolean;
/**
 * Checks whether the ped is getting into a vehicle.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is getting into a vehicle, otherwise false.
 */
declare function IsPedGettingIntoAVehicle(ped: Ped): boolean;
/**
 * Checks whether the ped is getting up.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @returns true if the ped is getting up, otherwise false.
 */
declare function IsPedGettingUp(ped: Ped): boolean;
/**
 * Always returns false in this version, even while moving into cover.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns Always false on this version.
 */
declare function IsPedGoingIntoCover(ped: Ped): boolean;
/**
 * Checks whether the ped leads the specified group.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param group Script group handle from CreateGroup or GetPedGroupIndex.
 * @returns true if the ped leads the specified group, otherwise false.
 */
declare function IsPedGroupLeader(ped: Ped, group: Group): boolean;
/**
 * Checks whether the ped belongs to the specified group.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param group Ped group handle, such as the result of GetPedGroupIndex.
 * @param includeIndirect true also tests indirect membership through a leader. Default is false.
 * @returns true if the ped belongs to the specified group, otherwise false.
 */
declare function IsPedGroupMember(ped: Ped, group: Group, includeIndirect?: boolean): boolean;
/**
 * Checks whether the ped is heading toward a position within a tolerance.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param position World coordinates of the point, in metres.
 * @param angle Horizontal angular tolerance in degrees. 180 covers a half-turn.
 * @returns true if the ped is heading toward a position within a tolerance, otherwise false.
 */
declare function IsPedHeadingTowardsPosition(ped: Ped, position: Place, angle: number): boolean;
/**
 * Checks whether the ped is human.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is human, otherwise false.
 */
declare function IsPedHuman(ped: Ped): boolean;
/**
 * Tests whether the ped participates in a conversation under the selected filter.
 * @param ped Ped whose speech, audio or path state is used. Supply a live ped handle.
 * @param conversationFilter False checks the participant list. True also requires the participant's activity flag. The exact gameplay meaning of that flag is not known yet.
 * @returns True when the ped passes the selected membership test.
 */
declare function IsPedInAnyConversation(ped: Ped, conversationFilter: boolean): boolean;
/**
 * Checks whether the ped occupies a vehicle, optionally including target vehicles.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param includeTargetA If no vehicle is occupied, also check the primary transport target. This branch takes precedence over the secondary lookup. Seen in the game: false, true. Default is false.
 * @param includeTargetB If no vehicle is occupied and the first switch is off, check a secondary transport target. The corresponding task states are not known yet. Seen in the game: false, true. Default is false.
 * @param invertFilter Reverses the filter applied by the target lookup. Its effect during entry or exit is not confirmed yet. Seen in the game: false, true. Default is false.
 * @returns true if the ped occupies a vehicle or matches one of the selected transport targets, otherwise false.
 */
declare function IsPedInAnyVehicle(ped: Ped, includeTargetA?: boolean, includeTargetB?: boolean, invertFilter?: boolean): boolean;
/**
 * Checks whether the ped is in combat with the specified target.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param targetPed Ped targeted by the first character.
 * @returns true if the ped is in combat with the specified target, otherwise false.
 */
declare function IsPedInCombat(ped: Ped, targetPed: Ped): boolean;
/**
 * Checks whether the ped participates in the specified conversation.
 * @param conversation The conversation, by its name or its number in the game data.
 * @param ped Ped whose speech, audio or path state is used. Supply a live ped handle.
 * @param conversationFilter Conversation membership filter. Both states occur. Which participants it includes is not confirmed yet. Seen in the game: false.
 * @returns True if the ped participates in the specified conversation, otherwise false.
 */
declare function IsPedInCurrentConversation(conversation: Hash, ped: Ped, conversationFilter?: boolean): boolean;
/**
 * Checks whether the ped belongs to a group.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param groupOption true includes an alternative membership lookup when the primary group lookup fails. Seen in the game: false.
 * @returns true if the ped belongs to a group, otherwise false.
 */
declare function IsPedInGroup(ped: Ped, groupOption?: boolean): boolean;
/**
 * Checks whether the ped is in melee combat.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is in melee combat, otherwise false.
 */
declare function IsPedInMeleeCombat(ped: Ped): boolean;
/**
 * Checks whether the ped is in navigable water.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is in navigable water, otherwise false.
 */
declare function IsPedInNavigableWater(ped: Ped): boolean;
/**
 * Checks whether the ped is in parachute free fall.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is in parachute free fall, otherwise false.
 */
declare function IsPedInParachuteFreeFall(ped: Ped): boolean;
/**
 * Searches for another living ped around a point and tests its relationship to the supplied ped. The exact relationship is not confirmed yet.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param position World coordinates of the point, in metres.
 * @param radius Radius measured from the supplied centre, in metres. Seen in the game: 4.
 * @param areaOption Switch forwarded to the relationship check between each candidate and the reference ped. The category selected by true is not known yet. Seen in the game: false.
 * @returns true if a living candidate near the point passes the relationship test against the supplied ped.
 */
declare function IsPedInPoint(ped: Ped, position: Place, radius: number, areaOption?: boolean): boolean;
/**
 * Checks occupancy of a specific vehicle. If the ped has no current vehicle, the switches can extend the lookup to a target vehicle.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param vehicle Vehicle being tested or entered. Use a current vehicle handle.
 * @param includeTargetA If no vehicle is occupied, also check the primary transport target. This branch takes precedence over the secondary lookup. Seen in the game: false, true.
 * @param includeTargetB If no vehicle is occupied and the first switch is off, check a secondary transport target. The corresponding task states are not known yet. Seen in the game: false, true.
 * @param invertFilter Reverses the filter applied by the target lookup. Its effect during entry or exit is not confirmed yet. Seen in the game: false, true.
 * @returns true if the occupied vehicle or one of the selected fallback targets matches vehicle.
 */
declare function IsPedInVehicle(ped: Ped, vehicle: Vehicle, includeTargetA: boolean, includeTargetB: boolean, invertFilter: boolean): boolean;
/**
 * Checks whether the ped is in a wounded writhing state.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @returns true if the ped is in a wounded writhing state, otherwise false.
 */
declare function IsPedInWrithe(ped: Ped): boolean;
/**
 * Checks whether the ped is intimidated.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is intimidated, otherwise false.
 */
declare function IsPedIntimidated(ped: Ped): boolean;
/**
 * Checks whether the ped is investigating a disturbance.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is investigating a disturbance, otherwise false.
 */
declare function IsPedInvestigating(ped: Ped): boolean;
/**
 * Checks whether the ped is taking a vehicle from its occupant.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is taking a vehicle from its occupant, otherwise false.
 */
declare function IsPedJacking(ped: Ped): boolean;
/**
 * Checks whether the ped is jumping.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is jumping, otherwise false.
 */
declare function IsPedJumping(ped: Ped): boolean;
/**
 * Checks whether the ped is jumping out of a vehicle.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is jumping out of a vehicle, otherwise false.
 */
declare function IsPedJumpingOutOfVehicle(ped: Ped): boolean;
/**
 * Checks whether the ped leads a group.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param groupOption Additional group switch. What each state does is not known yet.
 * @returns true if the ped leads a group, otherwise false.
 */
declare function IsPedLeadingAnyGroup(ped: Ped, groupOption?: boolean): boolean;
/**
 * Checks whether the ped is looking towards a position.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param position World position in x, y, z order.
 * @param tolerance Tolerance used in the direction test. The angular scale is not confirmed yet. Seen in the game: 0.1, 1.0.
 * @returns true if the ped is looking towards a position, otherwise false.
 */
declare function IsPedLookingAtCoord(ped: Ped, position: Place, tolerance: number): boolean;
/**
 * Checks whether the game classifies the ped as male.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the game classifies the ped as male, otherwise false.
 */
declare function IsPedMale(ped: Ped): boolean;
/**
 * Checks whether the ped uses the supplied model identifier.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param modelId Model name, or its hash (GetHashKey).
 * @returns true if the ped uses the supplied model identifier, otherwise false.
 */
declare function IsPedModel(ped: Ped, modelId: Hash): boolean;
/**
 * Checks whether the ped is on foot.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is on foot, otherwise false.
 */
declare function IsPedOnFoot(ped: Ped): boolean;
/**
 * Checks whether the ped is on the specified vehicle.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param vehicle Vehicle being tested or entered. Use a current vehicle handle.
 * @returns true if the ped is on the specified vehicle, otherwise false.
 */
declare function IsPedOnSpecificVehicle(ped: Ped, vehicle: Vehicle): boolean;
/**
 * Checks whether the ped is currently on the specified transport.
 * @param ped Character whose state or task is being inspected or changed.
 * @param transport Live transport entity whose seats or configuration are being used.
 * @returns True when the ped is on the specified transport.
 */
declare function IsPedOnTransportEntity(ped: Ped, transport: Entity): boolean;
/**
 * Checks whether the ped is on a vehicle.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param vehicleFilter Additional vehicle filter switch. What each state does is not known yet. Seen in the game: false, true.
 * @returns true if the ped is on a vehicle, otherwise false.
 */
declare function IsPedOnVehicle(ped: Ped, vehicleFilter: boolean): boolean;
/**
 * Checks the current melee action by hash, or by matching any requested action bit when the hash is zero.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param actionMask Melee-action bit mask used when actionHash is zero. Recognised tests include bits 0, 2, 3, 4, 5, 9, 10, 12 and 13. Bit 15 accepts any active action. Seen in the game: 1, 8.
 * @param actionHash Exact melee-action identifier. A nonzero value takes priority over the mask. Seen in the game: 0x00000000.
 * @returns true if the current melee action matches the hash or one of the requested action bits.
 */
declare function IsPedPerformingMeleeAction(ped: Ped, actionMask: number, actionHash?: Hash): boolean;
/**
 * Checks whether the ped is in a ragdoll state.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is in a ragdoll state, otherwise false.
 */
declare function IsPedRagdoll(ped: Ped): boolean;
/**
 * Checks whether the ped is ready to render.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is ready to render, otherwise false.
 */
declare function IsPedReadyToRender(ped: Ped): boolean;
/**
 * Checks whether the ped is reloading.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is reloading, otherwise false.
 */
declare function IsPedReloading(ped: Ped): boolean;
/**
 * Tests whether the ped is responding to the event type.
 * @param ped Ped whose reaction, profile or event history is used.
 * @param eventOrdinal What it reacts to, by its number: numbers.md has the 271 of them.
 * @returns True if the ped is responding.
 */
declare function IsPedRespondingToEvent(ped: Ped, eventOrdinal: number): boolean;
/**
 * Checks whether the ped is responding to a threat.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is responding to a threat, otherwise false.
 */
declare function IsPedRespondingToThreat(ped: Ped): boolean;
/**
 * Checks whether the ped is running.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @returns true if the ped is running, otherwise false.
 */
declare function IsPedRunning(ped: Ped): boolean;
/**
 * Checks for a mobile phone task on the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param phoneFilter Additional task filter. false is observed. The distinction made by true is not confirmed yet. Seen in the game: false.
 * @returns true when the phone task matches the supplied filter.
 */
declare function IsPedRunningMobilePhoneTask(ped: Ped, phoneFilter?: boolean): boolean;
/**
 * Checks whether the ped is performing an item interaction.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param taskOption Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @returns true if the ped is performing an item interaction, otherwise false.
 */
declare function IsPedRunningTaskItemInteraction(ped: Ped, taskOption?: boolean): boolean;
/**
 * Checks whether the ped is firing a weapon.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is firing a weapon, otherwise false.
 */
declare function IsPedShooting(ped: Ped): boolean;
/**
 * Checks whether the ped is seated in a vehicle.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @returns true if the ped is seated in a vehicle, otherwise false.
 */
declare function IsPedSittingInAnyVehicle(ped: Ped): boolean;
/**
 * Checks whether the ped is seated in the specified vehicle.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param vehicle Vehicle being tested or entered. Use a current vehicle handle.
 * @returns true if the ped is seated in the specified vehicle, otherwise false.
 */
declare function IsPedSittingInVehicle(ped: Ped, vehicle: Vehicle): boolean;
/**
 * Checks whether the ped is sprinting.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @returns true if the ped is sprinting, otherwise false.
 */
declare function IsPedSprinting(ped: Ped): boolean;
/**
 * Checks whether the ped is standing still.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @returns true if the ped is standing still, otherwise false.
 */
declare function IsPedStill(ped: Ped): boolean;
/**
 * Checks whether the ped has stopped moving.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped has stopped moving, otherwise false.
 */
declare function IsPedStopped(ped: Ped): boolean;
/**
 * Checks whether the ped is moving sideways in a strafe.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @returns true if the ped is moving sideways in a strafe, otherwise false.
 */
declare function IsPedStrafing(ped: Ped): boolean;
/**
 * Checks whether the ped is swimming.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is swimming, otherwise false.
 */
declare function IsPedSwimming(ped: Ped): boolean;
/**
 * Checks whether the ped has reached full submersion.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true when the ped's submersion level equals 1.0, otherwise false.
 */
declare function IsPedSwimmingUnderWater(ped: Ped): boolean;
/**
 * Checks whether the ped is trying to enter a locked vehicle.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is trying to enter a locked vehicle, otherwise false.
 */
declare function IsPedTryingToEnterALockedVehicle(ped: Ped): boolean;
/**
 * Checks whether the ped is using action movement mode.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is using action movement mode, otherwise false.
 */
declare function IsPedUsingActionMode(ped: Ped): boolean;
/**
 * Returns the same action mode state as IsPedUsingActionMode in this version.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the alternative action-mode check is active for this ped.
 */
declare function IsPedUsingActionMode2(ped: Ped): boolean;
/**
 * Checks for an active scenario. The switch admits a second scenario-state bit.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param includeSecondary true also accepts the secondary scenario state. false requires the primary state. Seen in the game: false, true.
 * @returns true if an active scenario is detected, otherwise false.
 */
declare function IsPedUsingAnyScenario(ped: Ped, includeSecondary: boolean): boolean;
/**
 * Checks whether the entity is using the named scenario type.
 * @param entity World entity to inspect or modify.
 * @param scenarioType Name or hash of the scenario type to match.
 * @returns true if the entity is using the named scenario type, otherwise false.
 */
declare function IsPedUsingScenarioHash(entity: Entity, scenarioType: Hash): boolean;
/**
 * Checks whether the active scenario matches the supplied scenario identifier.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param scenarioId 64-bit identifier of the scenario to match.
 * @returns true if the active scenario matches the supplied scenario identifier, otherwise false.
 */
declare function IsPedUsingThisScenario(ped: Ped, scenarioId: number | string): boolean;
/**
 * Checks whether the ped is vaulting an obstacle.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped is vaulting an obstacle, otherwise false.
 */
declare function IsPedVaulting(ped: Ped): boolean;
/**
 * Checks whether visibility tracking is active for the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if visibility tracking is active for the ped, otherwise false.
 */
declare function IsPedVisibilityTracked(ped: Ped): boolean;
/**
 * Checks whether the ped is walking.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @returns true if the ped is walking, otherwise false.
 */
declare function IsPedWalking(ped: Ped): boolean;
/**
 * Checks whether the primary weapon is in its ready-to-shoot state.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @returns true when the primary weapon exists and reports the ready state.
 */
declare function IsPedWeaponReadyToShoot(ped: Ped): boolean;
/**
 * Tests whether the persistent-character manager's count is greater than one.
 * @returns True if the persistent-character manager's count is greater than one.
 */
declare function IsPerscharManagerCountAboveOne(): boolean;
/**
 * Checks whether the persistent character is dead.
 * @param perschar Persistent-character record, obtained by looking up a character definition or converting a ped.
 * @returns true if the persistent character is dead, otherwise false.
 */
declare function IsPersistentCharacterDead(perschar: Perschar): boolean;
/**
 * Checks whether the persistent-character record can be resolved.
 * @param perschar Persistent-character record, obtained by looking up a character definition or converting a ped.
 * @returns true if the persistent-character record can be resolved, otherwise false.
 */
declare function IsPersistentCharacterValid(perschar: Perschar): boolean;
/**
 * Tests whether an action appears available. Strict mode requires activation. Both modes require an associated context.
 * @param actionId Identifier of the action being processed. Unsigned integer input. Which values are valid is not known yet.
 * @param requireActive Also requires an active action and additional context checks.
 * @returns Boolean result of the test.
 */
declare function IsPlayerActionAvailable(actionId: number, requireActive: boolean): boolean;
/**
 * Checks an ID with the player action manager.
 * @param actionId ID to look up in the action manager.
 * @returns The outcome of the test described here.
 */
declare function IsPlayerActionCodeRegistered(actionId: number): boolean;
/**
 * Checks the player ped's arrest state, optionally including the arrest task.
 * @param playerPed World ped controlled by the player. Use PlayerPedId().
 * @param includeArrestTask true also checks for the ongoing arrest task. false reads the base arrest state. Seen in the game: true.
 * @returns true for an arrest state matched by the selected test.
 */
declare function IsPlayerBeingArrested(playerPed: Ped, includeArrestTask: boolean): boolean;
/**
 * Checks whether the indexed player is dead.
 * @param player Local player index returned by GetPlayerIndex().
 * @returns true if the indexed player is dead, otherwise false.
 */
declare function IsPlayerDead(player: number): boolean;
/**
 * Checks whether the player is free aiming.
 * @param player Local player index returned by GetPlayerIndex().
 * @returns true if the player is free aiming, otherwise false.
 */
declare function IsPlayerFreeAiming(player: number): boolean;
/**
 * Checks whether the player is free aiming at the specified entity.
 * @param player Local player index returned by GetPlayerIndex().
 * @param entity World entity used as the target or attachment reference.
 * @returns true if the player is free aiming at the specified entity, otherwise false.
 */
declare function IsPlayerFreeAimingAtEntity(player: number, entity: Entity): boolean;
/**
 * Checks whether the player is using free focus.
 * @param player Local player index returned by GetPlayerIndex().
 * @returns true if the player is using free focus, otherwise false.
 */
declare function IsPlayerFreeFocusing(player: number): boolean;
/**
 * Checks whether the player is near a place the police noted during their current response. Each place carries the moment it was noted, and counts for a limited time from then. The game sets that time and the distance.
 * @param playerPed Player character to check or change.
 * @returns true when one of these places is both recent and near the player, otherwise false.
 */
declare function IsPlayerNearRecentCrimeDispatchEntry(playerPed: Ped): boolean;
/**
 * Checks a law enforcement flag for the player ped. Its precise role is unknown.
 * @param playerPed Current player character, normally PlayerPedId().
 * @returns True when the flag is set.
 */
declare function IsPlayerPedLawFlagSet(playerPed: Ped): boolean;
/**
 * Checks whether the indexed player is in the playing state.
 * @param player Local player index returned by GetPlayerIndex().
 * @returns true if the indexed player is in the playing state, otherwise false.
 */
declare function IsPlayerPlaying(player: number): boolean;
/**
 * Checks whether the player is changing from one character to another (a "player switch").
 * @returns true while the player is changing character, otherwise false.
 */
declare function IsPlayerSwitchInProgress(): boolean;
/**
 * Tells whether a player is talking, as heard on this PC.
 * @param player PlayerId() for yourself, or another player, by index or by ID on the server.
 * @returns talking (boolean) - true while their voice is heard here.
 */
declare function IsPlayerTalking(player: number): boolean;
/**
 * Checks whether the player is targeting anything.
 * @param player Local player index returned by GetPlayerIndex().
 * @returns true if the player is targeting anything, otherwise false.
 */
declare function IsPlayerTargettingAnything(player: number): boolean;
/**
 * Checks whether the player is targeting the specified entity.
 * @param player Local player index returned by GetPlayerIndex().
 * @param entity World entity used as the target or attachment reference.
 * @param targetOption Additional target switch. What each state does is not known yet.
 * @returns true if the player is targeting the specified entity, otherwise false.
 */
declare function IsPlayerTargettingEntity(player: number, entity: Entity, targetOption?: boolean): boolean;
/**
 * Checks whether a player teleport is in progress.
 * @returns true if a player teleport is in progress, otherwise false.
 */
declare function IsPlayerTeleportActive(): boolean;
/**
 * Tests whether the player ped's wanted level strictly exceeds the threshold.
 * @param playerPed World ped controlled by the player. Use PlayerPedId().
 * @param wantedLevel Wanted-level value or threshold in the game's wanted-level scale. Seen in the game: 0, 1, 4.
 * @returns true if the player ped's current wanted level is strictly greater than wantedLevel.
 */
declare function IsPlayerWantedLevelGreater(playerPed: Ped, wantedLevel: number): boolean;
/**
 * Tests whether the point lies inside the angled area.
 * @param position World position in metres, ordered x, y, z.
 * @param startPoint World coordinates of the start of the segment, in metres.
 * @param endPoint World coordinates of the end of the segment, in metres.
 * @param width Nonnegative distance in metres.
 * @param areaOption Additional area-test switch. The debug display effect is unverified. Seen in the game: 0.
 * @param includeZ True includes height in the area check. False selects the planar variant. Seen in the game: 1.
 * @returns True if the point lies inside the angled area.
 */
declare function IsPointInAngledArea(position: Place, startPoint: Place, endPoint: Place, width: number, areaOption: boolean | null, includeZ: boolean): boolean;
/**
 * Checks whether a point is in an eligible vehicle area. Can ignore the height difference before projection.
 * @param position World position.
 * @param areaOptFlat True uses the area's origin height instead of the point height for the test.
 * @returns Checks whether a point is in an eligible vehicle area. Can ignore the height difference before projection.
 */
declare function IsPointInVehicleArea(position: Place, areaOptFlat: boolean): boolean;
/**
 * Tests whether a world point lies inside the volume.
 * @param volume Handle of a world volume, as returned by a volume creation call.
 * @param position World-space location as x, y and z in metres.
 * @returns True when the point is inside the volume.
 */
declare function IsPointInVolume(volume: number, position: Place): boolean;
/**
 * Tests whether the point lies strictly inside a sphere associated with the character. Selects one of two radii and optionally bypasses the state check.
 * @param ped Handle of the target ped.
 * @param point Point to test in the coordinate system of the sphere centre.
 * @param useSecondRadius True selects the second radius, false the first.
 * @param bypassCheck True skips the additional check.
 * @returns True if the point lies strictly inside a sphere associated with the character.
 */
declare function IsPointInsidePedSphere(ped: Ped, point: Place, useSecondRadius: boolean, bypassCheck: boolean): boolean;
/**
 * Tests whether a world point is on the road network.
 * @param position World-space location as x, y and z in metres.
 * @returns True if a world point is on the road network, otherwise false.
 */
declare function IsPointOnRoad(position: Place): boolean;
/**
 * Tells whether a vehicle or a ped already stands at a place.
 * @param position Center of the query volume in world coordinates.
 * @param radius Use a positive radius in world units. It applies to all three axes.
 * @param filterA Enables the first search category. Its contents are not confirmed yet.
 * @param checkVehicles Includes vehicles in the search.
 * @param checkPeds Includes peds in the search.
 * @param filterD Enables a fourth category whose contents are not confirmed yet.
 * @param filterE True searches additional groups without changing categories. It adds nothing when filterA is true.
 * @param ignoreEntity Excludes this entity if found. Zero excludes no valid entity.
 * @param filterF true leaves out two kinds of characters, still without a name.
 * @returns true as soon as an entity looked for occupies the area; always false when no category is asked for.
 */
declare function IsPositionOccupied(position: Place, radius: number, filterA: boolean | null, checkVehicles: boolean | null, checkPeds: boolean | null, filterD: boolean | null, filterE: boolean | null, ignoreEntity: Entity, filterF?: boolean): boolean;
/**
 * Checks whether the primary radio controller is active. Another radio can still be selected if this returns false.
 * @returns Checks whether the primary radio controller is active. Another radio can still be selected if this returns false.
 */
declare function IsPrimaryRadioActive(): boolean;
/**
 * Checks for projectiles within the specified world-space bounds.
 * @param lowerCorner Corner defining one extreme of the world-space query box.
 * @param upperCorner Corner defining one extreme of the world-space query box.
 * @param playerOnly Candidate ownership filter restricting the query to the player.
 * @returns Checks for projectiles within the specified world-space bounds.
 */
declare function IsProjectileInArea(lowerCorner: Place, upperCorner: Place, playerOnly: boolean): boolean;
/**
 * Checks for a specified projectile type inside a world-space box.
 * @param lowerCorner Corner defining one extreme of the world-space query box.
 * @param upperCorner Corner defining one extreme of the world-space query box.
 * @param projectileHash 32-bit key selecting the simulated projectile or weapon type.
 * @param playerOnly Candidate ownership filter restricting the query to the player.
 * @returns Checks for a specified projectile type inside a world-space box.
 */
declare function IsProjectileTypeInArea(lowerCorner: Place, upperCorner: Place, projectileHash: Hash, playerOnly: boolean): boolean;
/**
 * Checks for projectiles of a given type within a radius.
 * @param center World-space location as x, y and z in metres.
 * @param projectileHash 32-bit key selecting the simulated projectile or weapon type.
 * @param radius Search or effect radius in metres, measured from the center.
 * @param playerOnly Candidate ownership filter restricting the query to the player.
 * @returns Checks for projectiles of a given type within a radius.
 */
declare function IsProjectileTypeWithinDistance(center: Place, projectileHash: Hash, radius: number, playerOnly: boolean): boolean;
/**
 * Reports whether the radio is changing stations.
 * @returns True if the radio is changing stations, otherwise false.
 */
declare function IsRadioRetuning(): boolean;
/**
 * Checks whether the relationship has reached one hundred points, regardless of a lower temporary cap.
 * @returns Checks whether the relationship has reached one hundred points, regardless of a lower temporary cap.
 */
declare function IsRelationshipAtFullPoints(): boolean;
/**
 * Checks for relationship state zero. Returns false if the manager is unavailable.
 * @returns Checks for relationship state zero. Returns false if the manager is unavailable.
 */
declare function IsRelationshipInInitialState(): boolean;
/**
 * Checks whether the progression lock is set. A breakdown can also prevent changes.
 * @returns Checks whether the progression lock is set. A breakdown can also prevent changes.
 */
declare function IsRelationshipProgressionLocked(): boolean;
/**
 * Checks whether the scenario blocking area is valid.
 * @param areaId Scenario blocking-area identifier from a successful creation.
 * @returns true if the scenario blocking area is valid, otherwise false.
 */
declare function IsScenarioBlockingAreaValid(areaId: number): boolean;
/**
 * Tests a flag on the definition associated with a scenario point. Returns false if the definition is missing.
 * @param definitionId Part of the scenario point reference used to resolve its definition.
 * @param flagIndex Flag index in the definition, such as 11 or 130.
 * @returns Boolean result of the operation.
 */
declare function IsScenarioDefinitionFlagSet(definitionId: number | string, flagIndex: number): boolean;
/**
 * Checks whether the scenario point is eligible for use, taking its group into account.
 * @param scenarioPoint 64-bit identifier of an existing scenario point.
 * @returns true if the scenario point is eligible for use, taking its group into account, otherwise false.
 */
declare function IsScenarioPointActive(scenarioPoint: number | string): boolean;
/**
 * Tests one numbered flag on a scenario point.
 * @param scenarioPoint Scenario point handle from a scenario search. Only the first 64-bit word is read.
 * @param flagIndex Index of the individual behaviour flag to read or change. Seen in the game: 84, 88, 24, 27, 65, 78.
 * @returns true when the operation reports success, otherwise false.
 */
declare function IsScenarioPointFlagSet(scenarioPoint: Entity, flagIndex: number): boolean;
/**
 * Checks whether the screen has finished fading in.
 * @returns True if the screen has finished fading in.
 */
declare function IsScreenFadedIn(): boolean;
/**
 * Checks whether the screen is fully faded to black.
 * @returns true if the screen is fully faded to black, otherwise false.
 */
declare function IsScreenFadedOut(): boolean;
/**
 * Checks whether the screen is currently fading in from black.
 * @returns True if the screen is currently fading in from black.
 */
declare function IsScreenFadingIn(): boolean;
/**
 * Checks whether the screen is currently fading to black.
 * @returns True if the screen is currently fading to black.
 */
declare function IsScreenFadingOut(): boolean;
/**
 * Returns true if the binding exists and its signed reference count is strictly positive.
 * @param bindingId Identifier of the binding to resolve. Unsigned integer input. Which values are valid is not known yet.
 * @returns Returns true if the binding exists and its signed reference count is strictly positive.
 */
declare function IsScriptBindingCountPositive(bindingId: number): boolean;
/**
 * Checks whether a global script camera shake is active.
 * @returns Checks whether a global script camera shake is active.
 */
declare function IsScriptGlobalShaking(): boolean;
/**
 * Reads one indexed flag, using groups of 32 bits within the selected record.
 * @param recordId Identifier of the record to resolve.
 * @param bitIndex Bit position in the record bitset.
 * @returns Boolean result of the operation.
 */
declare function IsScriptRecordBitSet(recordId: number, bitIndex: number): boolean;
/**
 * Tests whether the scripted conversation has been created.
 * @param conversation The conversation, by its name or its number in the game data.
 * @returns True if the scripted conversation has been created, otherwise false.
 */
declare function IsScriptedConversationCreated(conversation: Hash): boolean;
/**
 * Tells whether a conversation is loaded.
 * @param conversation The conversation, by its number in the game data.
 * @returns true once the conversation can start, otherwise false.
 */
declare function IsScriptedConversationLoaded(conversation: Hash): boolean;
/**
 * Tells whether a conversation is playing.
 * @param conversation The conversation, by its number in the game data.
 * @returns true while it plays. It can already be true just before the first line.
 */
declare function IsScriptedConversationPlaying(conversation: Hash): boolean;
/**
 * Tells whether a conversation is paused and ready to start again.
 * @param conversation The conversation, by its name or its number in the game data.
 * @returns true when the conversation is paused and can start again, otherwise false; false while it plays.
 */
declare function IsScriptedConversionOngoing(conversation: Hash): boolean;
/**
 * Checks whether scripted speech is disabled for the ped. Also returns true if the ped or its speech data is missing.
 * @param ped A ped in the world.
 * @returns Checks whether scripted speech is disabled for the ped. Also returns true if the ped or its speech data is missing.
 */
declare function IsScriptedSpeechDisabled(ped: Ped): boolean;
/**
 * Tests whether scripted speech is playing on the ped.
 * @param ped Ped whose speech, audio or path state is used. Supply a live ped handle.
 * @returns True if scripted speech is playing on the ped, otherwise false.
 */
declare function IsScriptedSpeechPlaying(ped: Ped): boolean;
/**
 * Checks whether a secondary weather type is forced.
 * @returns Checks whether a secondary weather type is forced.
 */
declare function IsSecondaryWeatherForced(): boolean;
/**
 * Checks that the train is present and its route index matches the selected point. No distance is computed.
 * @returns Checks that the train is present and its route index matches the selected point. No distance is computed.
 */
declare function IsSelectedMetroTrainAtAssignedPoint(): boolean;
/**
 * Checks whether the selected radio is active. An additional check of unknown purpose can be required.
 * @param skipExtraCheck True to check only the active flag, false to require the extra check as well.
 * @returns Checks whether the selected radio is active. An additional check of unknown purpose can be required.
 */
declare function IsSelectedRadioActive(skipExtraCheck: boolean): boolean;
/**
 * Checks whether the specified shocking event is still active.
 * @param eventId Identifier of the event instance.
 * @returns Boolean.
 */
declare function IsShockingEventActive(eventId: number): boolean;
/**
 * Tests for an active shocking stimulus of the specified type within a sphere.
 * @param eventOrdinal Internal event ordinal used by this operation.
 * @param center World coordinates at the center of the search.
 * @param radius Search radius in world-distance units.
 * @returns True if a matching stimulus is within range.
 */
declare function IsShockingEventInSphere(eventOrdinal: number, center: Place, radius: number): boolean;
/**
 * Tells whether a sound is playing.
 * @param soundId Index returned by CreateSound.
 * @returns True while the sound plays. It may read false before it starts.
 */
declare function IsSoundPlaying(soundId: number): boolean;
/**
 * Tells whether a created sound is prepared.
 * @param soundId Index returned by CreateSound.
 * @returns True once the sound is prepared.
 */
declare function IsSoundPrepared(soundId: number): boolean;
/**
 * Checks whether the selected special ability is active.
 * @param playerPed World ped controlled by the player. Use PlayerPedId().
 * @param abilitySlot Index of a special-ability slot on the player ped. Only use a known slot. Seen in the game: 0, 1.
 * @returns true if the selected special ability is active, otherwise false.
 */
declare function IsSpecialAbilityActive(playerPed: Ped, abilitySlot: number): boolean;
/**
 * Checks whether the selected special-ability slot is enabled.
 * @param playerPed World ped controlled by the player. Use PlayerPedId().
 * @param abilitySlot Index of a special-ability slot on the player ped. Only use a known slot.
 * @returns true if the selected special-ability slot is enabled, otherwise false.
 */
declare function IsSpecialAbilityEnabled(playerPed: Ped, abilitySlot: number): boolean;
/**
 * Checks for a queued request matching the special ID and its current inventory.
 * @param specialInventory Valid special ID mapped to an inventory. Exclude -1.
 * @returns Checks for a queued request matching the special ID and its current inventory.
 */
declare function IsSpecialInventoryBatchPending(specialInventory: number): boolean;
/**
 * Tests the supplied inventory identifier against the inventory manager.
 * @param inventoryId Identifier of the inventory supplying the selected entry.
 * @returns The outcome of the test described here.
 */
declare function IsSpecialInventoryRegistered(inventoryId: number): boolean;
/**
 * Tests a world-space sphere against the camera view.
 * @param position World position in metres, in x, y, z order.
 * @param radius Sphere or interaction radius in world metres. Use a nonnegative distance. Seen in the game: 0.5, 5, 10, 20.
 * @returns True if the sphere is visible to the camera.
 */
declare function IsSphereVisible(position: Place, radius: number): boolean;
/**
 * Tests a streamed texture dictionary record. A positive result from the initial check returns false. Otherwise the secondary lookup must succeed and the record must be in state 3.
 * @param recordValue Long value used to locate the texture record.
 * @param selector Selects a member or operation within the current context. Signed 32-bit input. Which values are valid is not known yet.
 * @returns Boolean result of the test.
 */
declare function IsTextureDictionaryEntryReady(recordValue: number | string, selector: number): boolean;
/**
 * Tells whether a loaded dictionary has a picture of this name.
 * @param dictionary Name of a dictionary of pictures, for example 'blips' (the icons of the map), or its number as a text. The names: pictures.md.
 * @param texture Name of the picture, for example 'blip_car'.
 * @returns true when the dictionary has this picture.
 */
declare function IsTextureInDict(dictionary: Hash, texture: Hash): boolean;
/**
 * Returns true for motorcycle and bicycle models. An unknown model or a different vehicle class gives false.
 * @param modelId Model name, or its hash (GetHashKey).
 * @returns Boolean. Returns true for motorcycle and bicycle models.
 */
declare function IsThisModelABike(modelId: Hash): boolean;
/**
 * Checks whether the model is classified as a boat.
 * @param modelId Model name, or its hash (GetHashKey).
 * @returns true if the model is classified as a boat, otherwise false.
 */
declare function IsThisModelABoat(modelId: Hash): boolean;
/**
 * Returns true for a vehicle model in the car class.
 * @param modelId Model name, or its hash (GetHashKey).
 * @returns Returns true for a vehicle model in the car class.
 */
declare function IsThisModelACar(modelId: Hash): boolean;
/**
 * Returns true for a vehicle model in the quadbike class.
 * @param modelId Model name, or its hash (GetHashKey).
 * @returns Returns true for a vehicle model in the quadbike class.
 */
declare function IsThisModelAQuadbike(modelId: Hash): boolean;
/**
 * Checks whether the model is classified as a train.
 * @param modelId Model name, or its hash (GetHashKey).
 * @returns true if the model is classified as a train, otherwise false.
 */
declare function IsThisModelATrain(modelId: Hash): boolean;
/**
 * Checks whether the specified game script thread is active.
 * @param threadId ID of a game script thread returned by the thread iterator.
 * @param includeExiting true includes threads that are exiting. Default is false.
 * @returns true if the specified game script thread is active, otherwise false.
 */
declare function IsThreadActive(threadId: number, includeExiting?: boolean): boolean;
/**
 * Tests whether the tracked entity is currently reported visible.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns True if the tracked entity is currently reported visible.
 */
declare function IsTrackedEntityVisible(entity: Entity): boolean;
/**
 * Checks that a tracked point exists and passes a state check. Visibility is tested separately.
 * @param trackingId Identifier of the tracked record. Signed 32-bit input. Which values are valid is not known yet.
 * @returns Boolean result of the test.
 */
declare function IsTrackedPointValid(trackingId: number): boolean;
/**
 * Checks whether a tracked point has been recorded as visible.
 * @param point Tracking handle returned by CreateTrackedPoint.
 * @returns True when more than ten pixels are visible for this point.
 */
declare function IsTrackedPointVisible(point: number): boolean;
/**
 * Checks whether a transport seat is occupied. The special selector -2 performs an aggregate occupancy check.
 * @param transport Live transport entity whose seats or configuration are being used.
 * @param seatIndex Seat selector for this transport. -1 maps to its first internal seat, 0 to its second. Valid seats depend on the model.
 * @returns True when the selected occupancy test passes.
 */
declare function IsTransportSeatOccupied(transport: Entity, seatIndex: number): boolean;
/**
 * Tells what the player used last.
 * @returns true with the keyboard and the mouse, false with a controller.
 */
declare function IsUsingKeyboardAndMouse(): boolean;
/**
 * Returns true for a positive interior number. This test alone does not establish that the interior is loaded.
 * @param interior Signed interior number. Positive values pass this particular check.
 * @returns True if the supplied signed number is greater than zero.
 */
declare function IsValidInterior(interior: number): boolean;
/**
 * Checks whether the vehicle has reached a halt under a halt request.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @returns true if the vehicle has reached a halt under a halt request, otherwise false.
 */
declare function IsVehicleBroughtToHalt(vehicle: Vehicle): boolean;
/**
 * Checks whether a particular vehicle door is broken.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param doorIndex Index of a door fitted to this model. Available doors depend on the vehicle. Seen in the game: 1, 3, 2, 0, 5.
 * @returns true if a particular vehicle door is broken, otherwise false.
 */
declare function IsVehicleDoorBroken(vehicle: Vehicle, doorIndex: number): boolean;
/**
 * Checks whether the selected vehicle door is fully open.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param doorIndex Index of a door fitted to this model. Available doors depend on the vehicle. Seen in the game: 1, 2, 3, 0, 5.
 * @returns true if the selected vehicle door is fully open, otherwise false.
 */
declare function IsVehicleDoorFullyOpen(vehicle: Vehicle, doorIndex: number): boolean;
/**
 * Checks whether the vehicle can still be driven.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param checkDamage Enables the first additional vehicle-state test. Its exact damage criterion is not confirmed yet. Accepts true or false.
 * @param checkCondition Enables a second rejection test after the first check succeeds. Accepts true or false.
 * @returns true if the vehicle can still be driven, otherwise false.
 */
declare function IsVehicleDriveable(vehicle: Vehicle, checkDamage: boolean, checkCondition: boolean): boolean;
/**
 * Checks whether the handbrake input is active.
 * @param vehicle Vehicle to inspect or change.
 * @returns Checks whether the handbrake input is active.
 */
declare function IsVehicleHandbrakeOn(vehicle: Vehicle): boolean;
/**
 * Tells whether the detailed model of the vehicle is loaded, not whether it is shown.
 * @param vehicle The vehicle, just created or just dressed.
 * @returns True once the detailed model of the vehicle is loaded.
 */
declare function IsVehicleHighDetail(vehicle: Vehicle): boolean;
/**
 * Checks whether the vehicle is performing a burnout.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @returns true if the vehicle is performing a burnout, otherwise false.
 */
declare function IsVehicleInBurnout(vehicle: Vehicle): boolean;
/**
 * Checks whether the vehicle is assigned to a carrier slot.
 * @param load Vehicle to carry.
 * @returns Checks whether the vehicle is assigned to a carrier slot.
 */
declare function IsVehicleInCarrierSlot(load: Entity): boolean;
/**
 * Checks whether the selected turn signal group is active.
 * @param vehicle Vehicle to inspect or change.
 * @param side Same side as the turn signal control. Side order is not confirmed yet.
 * @returns Checks whether the selected turn signal group is active.
 */
declare function IsVehicleIndicatorLightOn(vehicle: Vehicle, side: boolean): boolean;
/**
 * Tells whether a group of lights of a vehicle is lit.
 * @param vehicle The vehicle.
 * @param group The group of lights: 0x7A890C87 neons, 0xE3A0BAC9 high beams, 0xBD3F844B roof lights, 0x3A6B40DB auxiliary lights, 0x9A7EC23C fog lights, 0x964DEABD lights off.
 * @returns true when the group is lit.
 */
declare function IsVehicleLightGroupOn(vehicle: Vehicle, group: Hash): boolean;
/**
 * Checks whether the vehicle associated with the second reference is the supplied vehicle.
 * @param vehicle Vehicle whose component is accessed.
 * @param otherEntity Live entity reference. Its subtype is not confirmed yet.
 * @returns True when the documented test succeeds, otherwise false.
 */
declare function IsVehicleLinkedToEntity(vehicle: Vehicle, otherEntity: Entity): boolean;
/**
 * Checks whether the second vehicle is linked to the first as a load.
 * @param carrier Carrier vehicle equipped for this link.
 * @param load Vehicle to carry.
 * @returns Checks whether the second vehicle is linked to the first as a load.
 */
declare function IsVehicleLinkedToVehicle(carrier: Entity, load: Entity): boolean;
/**
 * Tells whether a vehicle can take parts.
 * @param vehicle Existing vehicle to check. A missing reference returns false.
 * @returns true when the vehicle takes parts; false when it does not or does not exist. Check the part you want separately.
 */
declare function IsVehicleModdable(vehicle: Vehicle): boolean;
/**
 * Checks whether the vehicle uses the specified model.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param modelId Model name, or its hash (GetHashKey).
 * @returns true if the vehicle uses the specified model, otherwise false.
 */
declare function IsVehicleModel(vehicle: Vehicle, modelId: Hash): boolean;
/**
 * Checks a flag on a road node. Returns false for an invalid node or index.
 * @param nodeId Road network node ID.
 * @param nodeFlag Flag index from 0 through 24, not a mask.
 * @returns Checks a flag on a road node. Returns false for an invalid node or index.
 */
declare function IsVehicleNodeFlagSet(nodeId: number, nodeFlag: number): boolean;
/**
 * Tests the node identifier's low 16 bits. The value with all 16 bits set is invalid.
 * @param nodeId Vehicle navigation node identifier returned by a node lookup. Seen in the game: 0, 1.
 * @returns Tests the node identifier's low 16 bits. The value with all 16 bits set is invalid.
 */
declare function IsVehicleNodeIdValid(nodeId: number): boolean;
/**
 * Checks whether the vehicle is on all its wheels.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @returns true if the vehicle is on all its wheels, otherwise false.
 */
declare function IsVehicleOnAllWheels(vehicle: Vehicle): boolean;
/**
 * Checks whether a group in the vehicle's zone contains at least two references to that vehicle.
 * @param vehicleLive Valid loaded vehicle.
 * @returns Checks whether a group in the vehicle's zone contains at least two references to that vehicle.
 */
declare function IsVehicleRepeatedInAreaGroup(vehicleLive: Vehicle): boolean;
/**
 * Detects likely reversing from motion or driving state.
 * @param vehicle Vehicle to inspect or change.
 * @returns Detects likely reversing from motion or driving state.
 */
declare function IsVehicleReversing(vehicle: Vehicle): boolean;
/**
 * Checks whether the vehicle is running the requested task after translating the task ID.
 * @param vehicle Available vehicle or null handle.
 * @param vehicleTask Task type to look for on the vehicle.
 * @returns Checks whether the vehicle is running the requested task after translating the task ID.
 */
declare function IsVehicleScriptTaskActive(vehicle: Vehicle, vehicleTask: number): boolean;
/**
 * Checks whether the requested seat is available.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param seatIndex Seat relative to the driver. -1 selects the driver and 0 the first passenger. Available seats depend on the model. Seen in the game: -2, 4, 0.
 * @returns true if the requested seat is available, otherwise false.
 */
declare function IsVehicleSeatFree(vehicle: Vehicle, seatIndex: number): boolean;
/**
 * Checks whether the vehicle siren is switched on. Its sound may be muted.
 * @param vehicle Vehicle whose siren state to check.
 * @returns Boolean result of the test.
 */
declare function IsVehicleSirenOn(vehicle: Vehicle): boolean;
/**
 * Checks whether the vehicle is stopped.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @returns true if the vehicle is stopped, otherwise false.
 */
declare function IsVehicleStopped(vehicle: Vehicle): boolean;
/**
 * Checks whether the selected stuck timer has reached the specified time.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param timerIndex Selector for the vehicle's stuck timer. Seen in the game: 0, 1, 2, 3.
 * @param durationMs Elapsed-time threshold in milliseconds, capped at 65535. Seen in the game: 5000, 15000, 1000.
 * @returns true if the selected stuck timer has reached the specified time, otherwise false.
 */
declare function IsVehicleStuckTimerUp(vehicle: Vehicle, timerIndex: number, durationMs: number): boolean;
/**
 * Checks whether the selected tyre is burst or, if requested, completely flat.
 * @param vehicle Vehicle whose component is accessed.
 * @param wheelIndex Wheel index from 0 to 7, for a wheel fitted to the vehicle.
 * @param completely True requires zero, false checks for a value strictly below 1000.
 * @returns Boolean result of the test.
 */
declare function IsVehicleTyreBurst(vehicle: Vehicle, wheelIndex: number, completely: boolean): boolean;
/**
 * Checks whether the selected vehicle window is intact.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param windowIndex Index of a window fitted to the vehicle.
 * @returns true if the selected vehicle window is intact, otherwise false.
 */
declare function IsVehicleWindowIntact(vehicle: Vehicle, windowIndex: number): boolean;
/**
 * Checks whether a volume lock request is still recognized.
 * @param lockRequest Identifier returned for a request to lock a volume.
 * @returns True if a volume lock request is still recognized, otherwise false.
 */
declare function IsVolumeLockRequestValid2(lockRequest: number): boolean;
/**
 * Reports whether a user waypoint is active on the map.
 * @returns True if a user waypoint is active on the map, otherwise false.
 */
declare function IsWaypointActive(): boolean;
/**
 * Checks whether the ped is following a particular waypoint recording.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param recordingId 32-bit identifier for a waypoint recording. Use the same identifier for loading and playback.
 * @returns true if the ped is following a particular waypoint recording, otherwise false.
 */
declare function IsWaypointPlaybackGoingOnForPed(ped: Ped, recordingId: number): boolean;
/**
 * Checks whether the vehicle is following the specified waypoint recording.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param recordingId 32-bit identifier for a waypoint recording. Use the same identifier for loading and playback.
 * @returns true if the vehicle is following the specified waypoint recording, otherwise false.
 */
declare function IsWaypointPlaybackGoingOnForVehicle(vehicle: Vehicle, recordingId: number): boolean;
/**
 * Checks the firearm classification of a weapon definition.
 * @param weaponHash Weapon definition name or hash, for example weaponspec_autorifle_special_default.
 * @returns true if the definition is flagged as a firearm.
 */
declare function IsWeaponAGun(weaponHash: Hash): boolean;
/**
 * Checks the binoculars classification of a weapon definition.
 * @param weaponHash Weapon definition name or hash, for example weaponspec_autorifle_special_default.
 * @returns true when the binoculars property is present.
 */
declare function IsWeaponBinoculars(weaponHash: Hash): boolean;
/**
 * Checks the first kit classification on a weapon definition.
 * @param weaponHash Weapon definition name or hash, for example weaponspec_autorifle_special_default.
 * @returns true if the first kit property is present. A definition may be checked with IsWeaponKit2 separately.
 */
declare function IsWeaponKit(weaponHash: Hash): boolean;
/**
 * Checks the second kit classification on a weapon definition.
 * @param weaponHash Weapon definition name or hash, for example weaponspec_autorifle_special_default.
 * @returns true if the second kit property is present.
 */
declare function IsWeaponKit2(weaponHash: Hash): boolean;
/**
 * Checks the knife classification on a weapon definition.
 * @param weaponHash Weapon definition name or hash, for example weaponspec_autorifle_special_default.
 * @returns true when the knife property is present.
 */
declare function IsWeaponKnife(weaponHash: Hash): boolean;
/**
 * Tests membership in the launcher weapon group. An unknown weapon gives false.
 * @param weaponHash Hash of the weapon definition.
 * @returns Boolean. Tests membership in the launcher weapon group.
 */
declare function IsWeaponLauncher(weaponHash: Hash): boolean;
/**
 * Checks whether a weapon belongs to the melee group.
 * @param weaponHash Weapon definition name or hash, for example weaponspec_autorifle_special_default.
 * @returns true for the melee group.
 */
declare function IsWeaponMeleeWeapon(weaponHash: Hash): boolean;
/**
 * Checks whether a weapon is classified for one-handed use.
 * @param weaponHash Weapon definition name or hash, for example weaponspec_autorifle_special_default.
 * @returns true when the one-handed classification matches.
 */
declare function IsWeaponOneHanded(weaponHash: Hash): boolean;
/**
 * Checks whether a weapon belongs to the pistol group.
 * @param weaponHash Weapon definition name or hash, for example weaponspec_autorifle_special_default.
 * @returns true for the pistol group.
 */
declare function IsWeaponPistol(weaponHash: Hash): boolean;
/**
 * Checks whether a weapon belongs to the revolver group.
 * @param weaponHash Weapon definition name or hash, for example weaponspec_autorifle_special_default.
 * @returns true for the revolver group.
 */
declare function IsWeaponRevolver(weaponHash: Hash): boolean;
/**
 * Checks whether a weapon belongs to the rifle group.
 * @param weaponHash Weapon definition name or hash, for example weaponspec_autorifle_special_default.
 * @returns true for the rifle group.
 */
declare function IsWeaponRifle(weaponHash: Hash): boolean;
/**
 * Checks whether weapon selection is disabled for the ped, optionally for a particular weapon entry.
 * @param ped Character whose state or task is being inspected or changed.
 * @param weaponKey Optional weapon lookup key. Zero selects the general selection check.
 * @returns True if the requested selection is blocked.
 */
declare function IsWeaponSelectionDisabled(ped: Ped, weaponKey: Hash): boolean;
/**
 * Checks whether a weapon belongs to the shotgun group.
 * @param weaponHash Weapon definition name or hash, for example weaponspec_autorifle_special_default.
 * @returns true for the shotgun group.
 */
declare function IsWeaponShotgun(weaponHash: Hash): boolean;
/**
 * Checks whether a weapon definition has the silent property.
 * @param weaponHash Weapon definition name or hash, for example weaponspec_autorifle_special_default.
 * @returns true when the definition is flagged as silent.
 */
declare function IsWeaponSilent(weaponHash: Hash): boolean;
/**
 * Checks whether the weapon belongs to the submachine gun group.
 * @param weaponHash Hash of the weapon to check.
 * @returns Checks whether the weapon belongs to the submachine gun group.
 */
declare function IsWeaponSmg(weaponHash: Hash): boolean;
/**
 * Checks whether a weapon belongs to the sniper group.
 * @param weaponHash Weapon definition name or hash, for example weaponspec_autorifle_special_default.
 * @returns true for the sniper group.
 */
declare function IsWeaponSniper(weaponHash: Hash): boolean;
/**
 * Tests whether the weapon definition has the sports-equipment classification.
 * @param weaponHash Hash of the weapon definition.
 * @returns Boolean. Tests whether the weapon definition has the sports-equipment classification.
 */
declare function IsWeaponSportsEquipment(weaponHash: Hash): boolean;
/**
 * Checks whether a weapon belongs to the throwable group.
 * @param weaponHash Weapon definition name or hash, for example weaponspec_autorifle_special_default.
 * @returns true for the throwable group.
 */
declare function IsWeaponThrowable(weaponHash: Hash): boolean;
/**
 * Checks whether a weapon is classified for two-handed use.
 * @param weaponHash Weapon definition name or hash, for example weaponspec_autorifle_special_default.
 * @returns true when both two-handed classification bits match.
 */
declare function IsWeaponTwoHanded(weaponHash: Hash): boolean;
/**
 * Looks up a weapon definition by its name or hash.
 * @param weaponHash Weapon definition name or hash, for example weaponspec_autorifle_special_default.
 * @returns true if the definition exists.
 */
declare function IsWeaponValid(weaponHash: Hash): boolean;
/**
 * Checks for a pending world state change, including dependencies. Returns false for a missing record.
 * @param stateKey World state key to monitor for changes.
 * @returns true while a state is being put in place. Only seen false in game.
 */
declare function IsWorldStateChangePending(stateKey: Hash): boolean;
/**
 * Tests whether the target category offers a slot that the item can occupy.
 * @param itemHash Item definition key. Use the registered name or its 32-bit hash.
 * @param targetCategory Category key of the equipment target. It must offer the requested slot and differ from the item's category.
 * @param slotHash Slot definition key. It identifies a named position on an inventory item or its category.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns True if the item and the target category accept the specified slot.
 */
declare function ItemDatabaseCanEquipItemOnCategory(itemHash: Hash, targetCategory: Hash, slotHash: Hash, reserved?: number): boolean;
/**
 * Creates a catalogue collection by applying a structured filter.
 * @param catalogueFilter Twelve 32-bit words, little-endian. Word 3: an item category, the second word of ItemDatabaseFillOutItemInfo (0xE1452659: T-shirts and tank tops). Word 6: a type (0xC38FD3EF keeps 1 555 items). Word 7: a tag tested by ItemDatabaseDoesItemHaveTag (0xBA83522E: Jason, 0x207EC4AF: Lucia). The other words: leave them at 0.
 * @param filterFlags One byte per word 0 to 7: 1 when that word filters, 0 otherwise.
 * @param lastFlag The same switch for word 8
 * @param filterSelector 0. With 8, nothing is found.
 * @param collectionMode 0.
 * @returns collection (integer) - A collection handle in 0 through 4 on success, or -1 on failure. Release successful collections after use. ; outCount (integer) - Entry count in the new collection.
 */
declare function ItemDatabaseCreateItemCollection(catalogueFilter: Uint8Array | string, filterFlags: Uint8Array | string, lastFlag: boolean, filterSelector: number, collectionMode?: number): [number, number];
/**
 * Tests membership in the tag list of an item.
 * @param itemHash Item definition key. Use the registered name or its 32-bit hash.
 * @param tagHash Tag to look for. Zero and 0xFFFFFFFF always fail. Seen in the game: 0x3D627EF9, 0x207EC4AF, 0x3AA8CD12, 0x3BC4AC93, 0xE266A00F.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns True if the item has the requested tag. A missing item or tag returns false.
 */
declare function ItemDatabaseDoesItemHaveTag(itemHash: Hash, tagHash: Hash, reserved?: number): boolean;
/**
 * Reads one item entry in an award definition.
 * @param awardHash Catalogue key of the award being queried.
 * @param awardItemIndex Zero-based index below the number of items in the award.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns success (boolean) - True on successful lookup. Read the output only after success. ; outAwardItem (bytes[16]) - Item key and two award values.
 */
declare function ItemDatabaseFillOutAwardItemInfo(awardHash: Hash, awardItemIndex: number, reserved?: number): [boolean, string];
/**
 * Reads one unlock-flag record attached to an award.
 * @param awardHash Catalogue key of the award being queried.
 * @param flagIndex Zero-based index below the award's unlock-flag count. Seen in the game: 0.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns success (boolean) - True on successful lookup. Read the output only after success. ; outFlag (bytes[16]) - Award flag record. Use the contained key to identify the unlock.
 */
declare function ItemDatabaseFillOutAwardUnlockFlag(awardHash: Hash, flagIndex: number, reserved?: number): [boolean, string];
/**
 * Fills the display record for a bundle.
 * @param bundleHash Key of a bundle definition in the catalogue.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns completed (boolean) - Always true, even for an empty record. ; outUiData (bytes[24]) - Display data or an empty record.
 */
declare function ItemDatabaseFillOutBundleUiData(bundleHash: Hash, reserved?: number): [boolean, string];
/**
 * Reads the display data of a buyable award.
 * @param awardHash Catalogue key of the award being queried.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns success (boolean) - True on successful lookup. Read the output only after success. ; outUiData (bytes[24]) - Display data or an empty record.
 */
declare function ItemDatabaseFillOutBuyAwardUiData(awardHash: Hash, reserved?: number): [boolean, string];
/**
 * Builds the detailed catalogue record for an item name hash.
 * @param itemHash Item definition key. Use the registered name or its 32-bit hash.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns success (boolean) - True on successful lookup. Read the output only after success. ; outItemDetails (bytes[88]) - Full record, related lists and display data.
 */
declare function ItemDatabaseFillOutItemByName(itemHash: Hash, reserved?: number): [boolean, string];
/**
 * Copies the definition of an individual item effect.
 * @param effectHash Identifier of one effect, as listed for an item.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns success (boolean) - True on successful lookup. Read the output only after success. ; outEffectInfo (bytes[32]) - Seven words describing the effect.
 */
declare function ItemDatabaseFillOutItemEffectIdInfo(effectHash: Hash, reserved?: number): [boolean, string];
/**
 * Collects the effect identifiers associated with an item.
 * @param itemHash Item definition key. Use the registered name or its 32-bit hash.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns success (boolean) - True on successful lookup. Read the output only after success. ; outEffects (bytes[8]) - Destination for a game-managed list of effect identifiers.
 */
declare function ItemDatabaseFillOutItemEffectIds(itemHash: Hash, reserved?: number): [boolean, string];
/**
 * Copies the basic catalogue fields of an item into an output record.
 * @param itemHash Item definition key. Use the registered name or its 32-bit hash.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns success (boolean) - True on successful lookup. Read the output only after success. ; outItemInfo (bytes[40]) - Item key, category and other catalogue properties in 36 data bytes.
 */
declare function ItemDatabaseFillOutItemInfo(itemHash: Hash, reserved?: number): [boolean, string];
/**
 * Fills the item display record, using empty display data when the lookup fails.
 * @param itemHash Item definition key. Use the registered name or its 32-bit hash. Seen in the game: 0xC3A087DC.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns completed (boolean) - Always true, even for an empty record. ; outUiData (bytes[24]) - Display data or an empty record.
 */
declare function ItemDatabaseFillOutUiData(itemHash: Hash, reserved?: number): [boolean, string];
/**
 * Reads one entry from an item's list of acquisition costs.
 * @param itemHash Item definition key. Use the registered name or its 32-bit hash.
 * @param costIndex Zero-based index below the acquisition-cost count for this key.
 * @param costOption Compatibility selector for the cost context. This read uses the basic cost path and does not consult the selector. Pass 0. Seen in the game: 0.
 * @param costContext Additional evaluation context. Pass 0. This basic cost lookup bypasses contextual evaluation. Seen in the game: 0.
 * @returns success (boolean) - True on successful lookup. ; outCost (bytes[32]) - The cost record: its first 32-bit word is the kind of cost (0xC96FEC6B: the usual purchase price). ; parts (table) - What the cost asks, one row per part: { currency, amount }. The currency is an item key (0x7C407083 for the money of the game, its category 0xCE91D59E in ItemDatabaseFillOutItemInfo). Empty when the cost asks nothing.
 */
declare function ItemDatabaseGetAcquireCost(itemHash: Hash, costIndex: number, costOption?: number, costContext?: number): [boolean, string, any];
/**
 * Counts the acquisition-cost entries for an item key.
 * @param itemHash Item definition key. Use the registered name or its 32-bit hash. Seen in the game: 0xC791951B, 0x7CE0F1C9, 0xEC791F72.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns Number of acquisition-cost entries, from 0 through 65535. Zero also covers a missing definition.
 */
declare function ItemDatabaseGetAcquireCostsCount(itemHash: Hash, reserved?: number): number;
/**
 * Copies the cost modifiers attached to an award.
 * @param awardHash Catalogue key of the award being queried.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns success (boolean) - True on successful lookup. Read the output only after success. ; outModifiers (bytes[8]) - Price or cost modifier record. Its complete layout depends on the catalogue entry.
 */
declare function ItemDatabaseGetAwardCostModifiers(awardHash: Hash, reserved?: number): [boolean, string];
/**
 * Counts the item entries in an award.
 * @param awardHash Catalogue key of the award being queried.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns Number of item entries in the award, from 0 through 65535. Zero also covers a missing award.
 */
declare function ItemDatabaseGetAwardItemCount(awardHash: Hash, reserved?: number): number;
/**
 * Counts the unlock flags attached to an award.
 * @param awardHash Catalogue key of the award being queried.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns Number of unlock flags in the award, from 0 through 65535. A missing award returns zero.
 */
declare function ItemDatabaseGetAwardUnlockFlagCount(awardHash: Hash, reserved?: number): number;
/**
 * Reads one acquisition-cost entry for a bundle.
 * @param bundleHash Key of a bundle definition in the catalogue.
 * @param costIndex Zero-based index below the acquisition-cost count for this key.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns success (boolean) - True on successful lookup. Read the output only after success. ; outCost (bytes[32]) - Cost record, including managed lists of cost components.
 */
declare function ItemDatabaseGetBundleAcquireCost(bundleHash: Hash, costIndex: number, reserved?: number): [boolean, string];
/**
 * Counts the acquisition-cost entries for a bundle key.
 * @param bundleHash Key of a bundle definition in the catalogue.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns Number of acquisition-cost entries, from 0 through 65535. Zero also covers a missing definition.
 */
declare function ItemDatabaseGetBundleAcquireCostsCount(bundleHash: Hash, reserved?: number): number;
/**
 * Resolves the bundle associated with an item key.
 * @param itemHash Item definition key. Use the registered name or its 32-bit hash.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns The bundle key associated with the item, or zero if it has no matching bundle.
 */
declare function ItemDatabaseGetBundleId(itemHash: Hash, reserved?: number): number;
/**
 * Counts the immediate item entries at the root of a bundle.
 * @param bundleHash Key of a bundle definition in the catalogue.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns Number of immediate entries at the bundle root, or zero for a missing bundle.
 */
declare function ItemDatabaseGetBundleItemCount(bundleHash: Hash, reserved?: number): number;
/**
 * Reads the catalogue item at a position in a database collection.
 * @param databaseCollection Live catalogue collection handle, from 0 through 4. Inventory collections have a separate set of handles.
 * @param collectionIndex Zero-based index below the size returned when the collection was created.
 * @returns success (boolean) - True on successful lookup. Read the output only after success. ; outItemHash (Hash) - Item key at the requested index.
 */
declare function ItemDatabaseGetComponentItem(databaseCollection: number, collectionIndex: number): [boolean, number];
/**
 * Counts the slots that members of an item category fit.
 * @param categoryKey Catalogue item-category key owning the slot definitions.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns Number of compatible slot keys, from 0 through 65535. A missing category returns zero.
 */
declare function ItemDatabaseGetFitsSlotCount(categoryKey: Hash, reserved?: number): number;
/**
 * Reads one compatible slot key for an item category.
 * @param categoryKey Catalogue item-category key owning the slot definitions.
 * @param fitIndex Zero-based index below the category's compatible-slot count.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns success (boolean) - True on successful lookup. Read the output only after success. ; outSlotHash (Hash) - Key of the compatible slot.
 */
declare function ItemDatabaseGetFitsSlotInfo(categoryKey: Hash, fitIndex: number, reserved?: number): [boolean, number];
/**
 * Counts the slot definitions provided by an item category.
 * @param categoryKey Catalogue item-category key owning the slot definitions.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns Count of offered slot definitions, from 0 through 65535. A missing category has count 0.
 */
declare function ItemDatabaseGetHasSlotCount(categoryKey: Hash, reserved?: number): number;
/**
 * Reads one slot definition provided by a category.
 * @param categoryKey Catalogue item-category key owning the slot definitions.
 * @param slotIndexDef Zero-based index below the number of slots offered by the category.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns success (boolean) - True on successful lookup. Read the output only after success. ; outSlotInfo (bytes[16]) - Slot key, signed value and additional word.
 */
declare function ItemDatabaseGetHasSlotInfo(categoryKey: Hash, slotIndexDef: number, reserved?: number): [boolean, string];
/**
 * Looks up the path-set key paired with an item and a path selector.
 * @param itemHash Item definition key. Use the registered name or its 32-bit hash. Seen in the game: 0x7C407083 (currency_cash).
 * @param pathKey Selector matched against the item's path entries. The name default hashes to 0xE4DF46D5.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns The associated path-set key, or 0 when no entry matches.
 */
declare function ItemDatabaseGetItemPathset(itemHash: Hash, pathKey: Hash, reserved?: number): number;
/**
 * Copies the price modifiers attached to an item.
 * @param itemHash Item definition key. Use the registered name or its 32-bit hash.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns success (boolean) - True on successful lookup. Read the output only after success. ; outModifiers (bytes[8]) - Price or cost modifier record. Its complete layout depends on the catalogue entry.
 */
declare function ItemDatabaseGetItemPriceModifiers(itemHash: Hash, reserved?: number): [boolean, string];
/**
 * Tests for an entry in the priority-access award catalogue.
 * @param awardHash Catalogue key of the award being queried.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns True if a priority-access award record exists for the key.
 */
declare function ItemDatabaseGetPriorityAccessAward(awardHash: Hash, reserved?: number): boolean;
/**
 * Looks up a bundle definition by its catalogue key.
 * @param bundleHash Key of a bundle definition in the catalogue.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns True if the key resolves to a definition in this catalogue.
 */
declare function ItemDatabaseIsBundleValid(bundleHash: Hash, reserved?: number): boolean;
/**
 * Tests whether a buyable award definition exists.
 * @param awardHash Catalogue key of the award being queried.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns True if the key resolves to a definition in this catalogue.
 */
declare function ItemDatabaseIsBuyableAwardValid(awardHash: Hash, reserved?: number): boolean;
/**
 * Reads the intrinsic-item flag from the catalogue.
 * @param itemHash Item definition key. Use the registered name or its 32-bit hash.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns True if the item exists and its intrinsic flag is set.
 */
declare function ItemDatabaseIsIntrinsicItem(itemHash: Hash, reserved?: number): boolean;
/**
 * Checks for an item key in the item catalogue.
 * @param itemHash Item definition key. Use the registered name or its 32-bit hash. Seen in the game: 0xD74179C5, 0x38AA25DF, 0xC3A087DC.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns True if the key resolves to a definition in this catalogue.
 */
declare function ItemDatabaseIsKeyValid(itemHash: Hash, reserved?: number): boolean;
/**
 * Tells whether a shop of the game sells an item, for one character and one kind of display.
 * @param itemHash The item, as everywhere in the catalogue.
 * @param sellingMode How the shop sells. 0x154B9850 is the one of the game
 * @param shopList The list of the shop. A shop has one per character: 0xCF8E24BD is the one of Jason at NOLA.
 * @param displayType The kind of display, 0 for any. It is also the key of the name the game shows: 0x7E91CB52 for watches, 0x4131C710 for trousers.
 * @param reserved 0.
 * @returns True if the shop sells the item on this kind of display.
 */
declare function ItemDatabaseIsSoldInShop(itemHash: Hash, sellingMode: Hash, shopList: Hash, displayType?: Hash, reserved?: number): boolean;
/**
 * Counts the localization label types attached to an item.
 * @param itemHash Item definition key. Use the registered name or its 32-bit hash.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns Number of distinct label-type entries for this item, from 0 through 65535. A missing definition returns zero.
 */
declare function ItemDatabaseLocalizationGetNumLabelTypes(itemHash: Hash, reserved?: number): number;
/**
 * Counts the localized values under an item's label type.
 * @param itemHash Item definition key. Use the registered name or its 32-bit hash.
 * @param labelType Label type key returned for the item by ItemDatabaseLocalizationGetType. It selects the list to read.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns Number of values for that label type, from 0 through 65535. Zero if the type is missing.
 */
declare function ItemDatabaseLocalizationGetNumValues(itemHash: Hash, labelType: Hash, reserved?: number): number;
/**
 * Reads the type key for one entry in an item's localization list.
 * @param itemHash Item definition key. Use the registered name or its 32-bit hash.
 * @param labelIndex Zero-based index below the number of label types for the item.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns The label type key at the requested index, or zero when unavailable.
 */
declare function ItemDatabaseLocalizationGetType(itemHash: Hash, labelIndex: number, reserved?: number): number;
/**
 * Gives one text of an item of the game: its name, its maker, its description.
 * @param itemHash Item definition key. Use the registered name or its 32-bit hash.
 * @param labelType Label type key returned for the item by ItemDatabaseLocalizationGetType. It selects the list to read.
 * @param valueIndex Zero-based index below the value count for this item and label type. Seen in the game: 0.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns The label of the text, for GetLabelText; 0 when the item has no text of this kind.
 */
declare function ItemDatabaseLocalizationGetValue(itemHash: Hash, labelType: Hash, valueIndex: number, reserved?: number): number;
/**
 * Releases a catalogue item collection.
 * @param databaseCollection Live catalogue collection handle, from 0 through 4. Inventory collections have a separate set of handles.
 * @returns True if a live collection was released. An inactive or out-of-range handle returns false.
 */
declare function ItemDatabaseReleaseItemCollection(databaseCollection: number): boolean;
/**
 * Requests removal of a worn prop from the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param propOptionA Additional prop a switch. What each state does is not known yet. Seen in the game: false, true.
 * @param propOptionB Additional prop b switch. What each state does is not known yet. Seen in the game: false, true.
 * @param propOptionC Additional prop c switch. What each state does is not known yet. Seen in the game: false.
 */
declare function KnockOffPedProp(ped: Ped, propOptionA?: boolean, propOptionB?: boolean, propOptionC?: boolean): void;
/**
 * Requests that the ped be knocked off its vehicle.
 * @param ped Ped being examined or modified. Use a live ped handle.
 */
declare function KnockPedOffVehicle(ped: Ped): void;
/**
 * Tries to launch the entity toward the point and returns the calculated speed. Returns -1 for a missing entity. The result does not guarantee movement.
 * @param entity Live entity handle.
 * @param landingPoint Target point in the world at a nonzero horizontal distance.
 * @param elevationDegrees Launch angle above the horizontal in degrees, clamped to -89 through 89.
 * @returns Tries to launch the entity toward the point and returns the calculated speed. Returns -1 for a missing entity. The result does not guarantee movement.
 */
declare function LaunchEntityTowardsPoint(entity: Entity, landingPoint: Place, elevationDegrees: number): number;
/**
 * Requests a camera data dictionary for later use.
 * @param dictHash 32-bit name hash of the camera data dictionary. Use the same identifier for load, test and release.
 */
declare function LoadCameraDataDict(dictHash: Hash): void;
/**
 * Reads a file inside a resource. Client reads require inclusion in the manifest's files list.
 * @param resourceName Registered resource name, such as GetCurrentResourceName().
 * @param fileName File path relative to the named resource. It must stay inside that resource.
 * @returns File contents as a byte string, or nil if unavailable. The size limit is 64 MiB.
 */
declare function LoadResourceFile(resourceName: string, fileName: string): string | null;
/**
 * Starts a directional scene streaming request and reports acceptance.
 * @param position World-space location as x, y and z in metres.
 * @param direction Second spatial vector controlling the direction of scene streaming. Its normalization is not confirmed yet.
 * @param radius Search or effect radius in metres, measured from the center.
 * @param loadFlags Scene streaming options. The complete set of supported flag bits is not confirmed yet.
 * @returns True if the request was accepted, otherwise false.
 */
declare function LoadSceneStart(position: Place, direction: Place, radius: number, loadFlags: number): boolean;
/**
 * Starts streaming a spherical scene and reports whether the request was accepted.
 * @param center World-space location as x, y and z in metres.
 * @param radius Search or effect radius in metres, measured from the center. Seen in the game: 20.
 * @param loadFlags Scene streaming options. The complete set of supported flag bits is not confirmed yet. Seen in the game: 1.
 * @returns True if the request was accepted, otherwise false.
 */
declare function LoadSceneStartSphere(center: Place, radius: number, loadFlags: number): boolean;
/**
 * Stops the current scene loading request.
 */
declare function LoadSceneStop(): void;
/**
 * Moves the loading of a reserved sound set forward.
 * @param soundSetId Index returned by RequestSoundSet.
 */
declare function LoadSoundSet(soundSetId: number): void;
/**
 * Returns the base-ten logarithm of a positive number.
 * @param positiveValue Strictly positive real number.
 * @returns Returns the base-ten logarithm of a positive number.
 */
declare function Log10(positiveValue: number): number;
/**
 * Marks an object as unavailable for carrying.
 * @param entity World entity affected by the operation.
 */
declare function MakeObjectNotCarriable(entity: Entity): void;
/**
 * Makes a ped drop the weapon of one place of their body, in hand or put away.
 * @param ped Ped who carries the weapon.
 * @param dropOption Keep true: with false, the ped keeps an empty place where the weapon was.
 * @param attachPoint Where the weapon is, 0 through 17: 0 in hand, 2 at the belt, 9 on the back.
 * @param updatePrimary Requests an additional equipment update after a successful drop from slot 0. false is observed.
 * @param processObject Applies additional processing to the created world object. false is observed. The visible difference is not confirmed yet.
 * @returns The weapon, now an object on the ground, or 0 when this place is empty.
 */
declare function MakePedDropWeapon(ped: Ped, dropOption?: boolean, attachPoint?: number, updatePrimary?: boolean, processObject?: boolean): Entity;
/**
 * Requests a reload of the character's primary weapon.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @returns true when the reload request was accepted. Completion can occur later.
 */
declare function MakePedReload(ped: Ped): boolean;
/**
 * Changes infinite trail vision for the specified player ability.
 * @param playerPed World ped controlled by the player. Use PlayerPedId().
 * @param abilitySlot Index of a special-ability slot on the player ped. Only use a known slot. Seen in the game: 0, 1.
 * @param enabled true enables the named behaviour or flag. false clears it. Seen in the game: false, true.
 */
declare function ModifyInfiniteTrailVision(playerPed: Ped, abilitySlot: number, enabled: boolean): void;
/**
 * Changes a player interaction prompt.
 * @param player Local player index returned by GetPlayerIndex().
 * @param promptType Category of interaction prompt.
 * @param promptMode Mode of the interaction prompt.
 * @param disabled true disables the selected feature. false releases that disable state.
 */
declare function ModifyPlayerUiPrompt(player: number, promptType: number, promptMode: number, disabled: boolean): void;
/**
 * Changes a player interaction prompt associated with a ped.
 * @param player Local player index returned by GetPlayerIndex().
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param promptType Category of interaction prompt.
 * @param promptMode Mode of the interaction prompt.
 * @param enabled true enables the named behaviour or flag. false clears it.
 */
declare function ModifyPlayerUiPromptForPed(player: number, ped: Ped, promptType: number, promptMode: number, enabled: boolean): void;
/**
 * Adjusts the vehicle's top speed.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param speedAdjustment Signed top-speed adjustment, clamped to [-99, 100]. Seen in the game: 0, -95, 60.
 */
declare function ModifyVehicleTopSpeed(vehicle: Vehicle, speedAdjustment: number): void;
/**
 * Changes the location associated with a volume lock.
 * @param lockRequest Identifier returned for a request to lock a volume.
 * @param position World-space location as x, y and z in metres.
 */
declare function ModifyVolumeLockLocation(lockRequest: number, position: Place): void;
/**
 * Uses another walkable ground: the one of a place put there by a layer (RequestIpl), such as the city of a mini-game.
 * @param swapId The walkable ground to use: its name, such as 'minigame_survivor', or its 64-bit number as text ('0x...').
 * @returns The constant integer 1, including before the queued change has been applied.
 */
declare function NavmeshActivateSwap(swapId: number | string): number;
/**
 * Clears a navigation path previously requested by the script and reports the result.
 * @param path Request ID returned by NavmeshRequestPath. Use it within the script that owns the request.
 * @returns True when the engine accepts the operation, otherwise false.
 */
declare function NavmeshClearRequestedPath(path: number): boolean;
/**
 * Goes back to the ordinary walkable ground of a place.
 * @param swapId The walkable ground to use: its name, such as 'minigame_survivor', or its 64-bit number as text ('0x...').
 * @returns The constant integer 1, including before the queued change has been applied.
 */
declare function NavmeshDeactivateSwap(swapId: number | string): number;
/**
 * Checks whether a navigation mesh swap is active.
 * @param swapId The walkable ground to use: its name, such as 'minigame_survivor', or its 64-bit number as text ('0x...').
 * @returns True if a navigation mesh swap is active, otherwise false.
 */
declare function NavmeshIsSwapActive(swapId: number | string): boolean;
/**
 * Requests a navigation path for a ped between two points and returns the request ID.
 * @param ped Who the path is for.
 * @param start Starting point in world coordinates.
 * @param destination Endpoint in world coordinates.
 * @param nodeFlags What the path may ask of the character. 1: on foot only, with nothing to climb. 0: it may go over a wall, for a character who can climb. The other bits (2, 4, 8, 16) changed nothing in our tests.
 * @returns The number of the path, for the other Navmesh functions. -1 when it is refused.
 */
declare function NavmeshRequestPath(ped: Ped, start: Place, destination: Place, nodeFlags: number): number;
/**
 * Returns the waypoint count for the requested path.
 * @param path Request ID returned by NavmeshRequestPath. Use it within the script that owns the request.
 * @returns Number of waypoints in the requested path.
 */
declare function NavmeshRequestedPathNumWaypoints(path: number): number;
/**
 * Returns the status code of an asynchronous path request.
 * @param path Request ID returned by NavmeshRequestPath. Use it within the script that owns the request.
 * @returns 2 while the game looks for the path, 1 once it has answered, 0 for a number it does not know.
 */
declare function NavmeshRequestedPathQueryStatus(path: number): number;
/**
 * Returns the world position of an indexed waypoint on the requested path.
 * @param path Request ID returned by NavmeshRequestPath. Use it within the script that owns the request.
 * @param waypointIndex Waypoint index. Use indices from zero to one less than the waypoint count.
 * @returns A three-component position in world coordinates.
 */
declare function NavmeshRequestedPathWaypointByIndex(path: number, waypointIndex: number): Vector3;
/**
 * Says whether a way was found, once the answer has come.
 * @param path The number that NavmeshRequestPath gave.
 * @returns True when there is a way, false when there is none.
 */
declare function NavmeshRequestedPathWaypointsFound(path: number): boolean;
/**
 * Returns a number about the ground of the path.
 * @param path The number that NavmeshRequestPath gave.
 * @returns 1 for each path found so far; 0 when there was none.
 */
declare function NavmeshRequestedPathWaypointsTerrain(path: number): number;
/**
 * Gives the entity of a network ID.
 * @param id A network ID.
 * @returns The entity here, or 0 when it is not near enough.
 */
declare function NetToEnt(id: number): Entity;
/**
 * Gives the object of a network ID.
 * @param id A network ID.
 * @returns The entity here, or 0 when it is not near enough.
 */
declare function NetToObj(id: number): Entity;
/**
 * Gives the ped of a network ID.
 * @param id A network ID.
 * @returns The entity here, or 0 when it is not near enough.
 */
declare function NetToPed(id: number): Ped;
/**
 * Gives the vehicle of a network ID.
 * @param id A network ID.
 * @returns The entity here, or 0 when it is not near enough.
 */
declare function NetToVeh(id: number): Vehicle;
/**
 * Compares two valid serialized gamer identities locally. The comparison works independently of a session.
 * @param firstHandle Serialized gamer identity supplied by the identity system. Requires a compatible identity object.
 * @param secondHandle Serialized gamer identity supplied by the identity system. Requires a compatible identity object.
 * @returns True if the two identities refer to the same gamer.
 */
declare function NetworkAreHandlesTheSame(firstHandle: Uint8Array | string, secondHandle: Uint8Array | string): boolean;
/**
 * Tells whether an entity with this network ID is here.
 * @param networkId A network ID.
 * @returns true when the entity is in this game, or known to the server.
 */
declare function NetworkDoesNetworkIdExist(networkId: number): boolean;
/**
 * Finds the entity that has a network ID.
 * @param networkId A number given by NetworkGetNetworkIdFromEntity.
 * @returns The entity in this game, or 0 when it is not in your world.
 */
declare function NetworkGetEntityFromNetworkId(networkId: number): Entity;
/**
 * Tells whether an entity is shared with the other players, or exists only in this game.
 * @param entity A ped, a vehicle or an object.
 * @returns true when every player nearby can see it.
 */
declare function NetworkGetEntityIsNetworked(entity: Entity): boolean;
/**
 * Gives the player who simulates an entity.
 * @param entity A ped, a vehicle or an object.
 * @returns Client: the index of the player, as in GetActivePlayers. Server: their server ID. -1: no one.
 */
declare function NetworkGetEntityOwner(entity: Entity): number;
/**
 * Writes the local gamer identity when a local profile is available. With no profile the destination is untouched.
 * @returns handleOut (bytes[16]) - 12-byte serialized identity when available.
 */
declare function NetworkGetLocalHandle(): string;
/**
 * Gives the number of an entity that is the same on the server and for every player.
 * @param entity A ped or a vehicle.
 * @returns The network ID, or 0 when the entity only exists in your game.
 */
declare function NetworkGetNetworkIdFromEntity(entity: Entity): number;
/**
 * Finds which player a character belongs to.
 * @param ped The character.
 * @returns The index of the player, or -1 when it is nobody's character.
 */
declare function NetworkGetPlayerIndexFromPed(ped: Ped): number;
/**
 * Writes the local profile identity when available. Single-player ignores the supplied player index.
 * @param playerIndex Player slot ignored for the local lookup.
 * @returns handleOut (bytes[16]) - 12-byte serialized identity when available.
 */
declare function NetworkHandleFromPlayer(playerIndex?: number): string;
/**
 * Tells whether this player simulates an entity. A shared entity lives in one game only, the others see a copy: orders, health and position are given there.
 * @param entity A ped, a vehicle or an object.
 * @returns true when this game simulates it: your orders are followed.
 */
declare function NetworkHasControlOfEntity(entity: Entity): boolean;
/**
 * Validates the contents of a serialized gamer identity locally. No session is required.
 * @param gamerHandle Serialized gamer identity supplied by the identity system. Requires a compatible identity object.
 * @returns True if the identity record passes the local validity checks.
 */
declare function NetworkIsHandleValid(gamerHandle: Uint8Array | string): boolean;
/**
 * Tells whether this player exists in your game right now.
 * @param player A player index, from GetActivePlayers().
 * @returns true for you and for a player who is in your world.
 */
declare function NetworkIsPlayerActive(player: number): boolean;
/**
 * Shows every player an entity that existed only in this game.
 * @param entity A ped, a vehicle or an object your script created for this player only.
 */
declare function NetworkRegisterEntityAsNetworked(entity: Entity): void;
/**
 * Asks to simulate an entity that another player simulates.
 * @param entity An entity a script created with isNetwork.
 * @returns true when this player already simulates it. false: asked, try again at the next frame.
 */
declare function NetworkRequestControlOfEntity(entity: Entity): boolean;
/**
 * Counts suppressed crimes for the player. A zero crime key requests the total.
 * @param playerPed Current player character, normally PlayerPedId().
 * @param crimeKey Crime category lookup key.
 * @returns Number of suppressed crimes, or zero if unavailable.
 */
declare function NumCrimesSuppressed(playerPed: Ped, crimeKey: Hash): number;
/**
 * Counts the visible pixels recorded for a tracked point.
 * @param point Tracking handle returned by CreateTrackedPoint.
 * @returns Number of visible pixels for the tracked point.
 */
declare function NumPixelsVisibleAtTrackedPoint(point: number): number;
/**
 * Gives the network ID of an object: the same number for every player.
 * @param object The object.
 * @returns Its network ID, or 0 when only your game has it.
 */
declare function ObjToNet(object: Prop): number;
/**
 * Delays automatic cleanup of the object until it is out of range.
 * @param object Handle of the world object. Fragment operations require a destructible object.
 */
declare function OnlyCleanUpObjectWhenOutOfRange(object: Prop): void;
/**
 * Starts recording a sequence of tasks and returns its number.
 * @returns sequence (integer) - The number of the new sequence.
 */
declare function OpenSequenceTask(): number;
/**
 * Finds a field in the parsed data of a record and returns its index.
 * @param recordId Loaded data ID.
 * @param fieldCode Code of the field whose index is needed.
 * @param selector Additional lookup selector, scope not confirmed yet.
 * @returns found (boolean) - True when the game found it. ; fieldIndex (integer) - The index of the field.
 */
declare function ParsedDataFindFieldIndex(recordId: number, fieldCode: number, selector: number): [boolean, number];
/**
 * Counts children of a node in a loaded data file. Returns zero if the file or node is unavailable.
 * @param fileId File handle returned by ParsedDataLoadFileHash for this request.
 * @param nodeId Node identifier belonging to this file.
 * @returns Child count, or zero for a missing file or node.
 */
declare function ParsedDataGetNumChildren(fileId: number, nodeId: number): number;
/**
 * Tests whether a parsed-data file handle has finished loading and has data available.
 * @param fileId File handle returned by ParsedDataLoadFileHash for this request.
 * @returns True when the request has usable data.
 */
declare function ParsedDataIsFileLoaded(fileId: number): boolean;
/**
 * Requests a parsed-data file. Returns its handle or -1 if the request failed.
 * @param fileHash Registered name or hash of the parsed-data file to request.
 * @returns File handle, or -1 on failure.
 */
declare function ParsedDataLoadFileHash(fileHash: Hash): number;
/**
 * Releases the caller's parsed-data file handle.
 * @param fileId File handle returned by ParsedDataLoadFileHash for this request.
 */
declare function ParsedDataUnloadFile(fileId: number): void;
/**
 * Pauses or resumes progression of the game clock.
 * @param paused True requests a paused state. False requests resumed operation.
 */
declare function PauseClock(paused: boolean): void;
/**
 * Pauses a timer. Repeating the call while paused preserves the original pause time.
 * @param timerId Timer ID in the current context.
 */
declare function PauseScriptTimer(timerId: number): void;
/**
 * Pauses the specified scripted conversation using four playback switches.
 * @param conversation The conversation, by its name or its number in the game data.
 * @param pauseOption1 Independent pause switch at this position. Its playback effect is not known yet. Seen in the game: false.
 * @param pauseOption2 Independent pause switch at this position. Its playback effect is not known yet. Seen in the game: true.
 * @param pauseOption3 Independent pause switch at this position. Its playback effect is not known yet. Seen in the game: false.
 * @param pauseOption4 Independent pause switch at this position. Its playback effect is not known yet. Seen in the game: true.
 */
declare function PauseScriptedConversation(conversation: Hash, pauseOption1?: boolean, pauseOption2?: boolean, pauseOption3?: boolean, pauseOption4?: boolean): void;
/**
 * Applies a speech relationship to the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param relationshipHash Identifier of a speech relationship definition. Seen in the game: partnerfreeroam (0x08B0B06A).
 * @returns Whether the requested change was accepted.
 */
declare function PedApplySpeechRelationship(ped: Ped, relationshipHash: Hash): boolean;
/**
 * Clears the ped's locomotion override.
 * @param ped Ped being examined or modified. Use a live ped handle.
 */
declare function PedClearLocoMotion(ped: Ped): void;
/**
 * Requests a locomotion preset with an optional target and expiry time.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param presetHash The mood, by its name or its hash: values.md has the 62 of them, for example "default_scared" or "default_angry". Load it first with RequestPedEmotionalPreset.
 * @param targetPed Other ped involved in the operation.
 * @param durationMs Duration in milliseconds. -1 leaves the timed-expiry fields unset. Seen in the game: 10000, -1.
 * @param flags Bit mask for this operation. The accepted combinations are only partially known. Seen in the game: 4.
 */
declare function PedEmotionalPresetLocoMotion(ped: Ped, presetHash: Hash, targetPed: Ped, durationMs: number, flags?: number): void;
/**
 * Checks whether the ped has a task to use a scenario.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @returns true if the ped has a task to use a scenario, otherwise false.
 */
declare function PedHasUseScenarioTask(ped: Ped): boolean;
/**
 * Checks whether the ped is in the base scenario state.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @returns true if the ped is in the base scenario state, otherwise false.
 */
declare function PedIsInScenarioBase(ped: Ped): boolean;
/**
 * Removes a speech relationship from the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param relationshipHash Identifier of a speech relationship definition. Seen in the game: partnerfreeroam (0x08B0B06A).
 */
declare function PedRemoveSpeechRelationship(ped: Ped, relationshipHash: Hash): void;
/**
 * Gives the network ID of a ped: the same number for every player.
 * @param ped The ped.
 * @returns Its network ID, or 0 when only your game has it.
 */
declare function PedToNet(ped: Ped): number;
/**
 * Checks whether a headshot killed the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if a headshot killed the ped, otherwise false.
 */
declare function PedWasKilledByHeadshot(ped: Ped): boolean;
/**
 * Hides the game HUD for this frame. Repeat each frame to keep it hidden.
 */
declare function PhotoModeThisFrame(): void;
/**
 * Returns a pin for the nearest matching map entity, or 0 if unavailable.
 * @param modelId Model name, or its hash (GetHashKey).
 * @param position Search center in world coordinates. The spatial role of this block is inferred.
 * @param pinFlags Search flags for the nearest matching map instance. Individual bits are not confirmed yet. Seen in the game: 11, 13, 15, 5, 9.
 * @returns A pin for the nearest matching map entity, or 0 if unavailable.
 */
declare function PinClosestMapEntity(modelId: Hash, position: Place, pinFlags: number): number;
/**
 * Returns a map pin for this entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns A map pin for this entity.
 */
declare function PinMapEntity(entity: Entity): number;
/**
 * Attempts to place the entity on the ground beneath it.
 * @param entity Current handle of the world entity to inspect or change.
 * @param groundOption Ground placement switch. The independent effect is not confirmed yet. Seen in the game: 0.
 * @returns True if the placement succeeds.
 */
declare function PlaceEntityOnGroundProperly(entity: Entity, groundOption?: boolean): boolean;
/**
 * Attempts to place an object on the ground.
 * @param object Handle of the world object. Fragment operations require a destructible object.
 * @param groundOption Ground placement switch. The independent effect is not confirmed yet.
 * @param secondGroundOption Ground placement switch. The independent effect is not confirmed yet.
 * @returns True if the placement succeeds.
 */
declare function PlaceObjectOnGroundProperly(object: Prop, groundOption?: boolean, secondGroundOption?: boolean): boolean;
/**
 * Says a line of the game from a place, with no character: a loudspeaker, a voice behind a door.
 * @param position Where the voice comes from.
 * @param speech What to say, and with which voice. Its fields are below. Bytes made with string.pack still work.
 * @returns True if the line was taken.
 */
declare function PlayAmbientSpeechFromPositionNative(position: Place, speech: { /** The line to say, by its name ('buddy_ch1_warning_reply') or its code. The code is not the one of GetHashKey: give the name. */ line: string; /** The voice: 'Jason', 'Lucia', or the hash of another. */ voice: Hash; /** Which recording of that line; -1: the game chooses. */ variant?: number; /** How it is said: 'SPEECH_PARAMS_STANDARD', 'SPEECH_PARAMS_FORCE', 'SPEECH_PARAMS_ALLOW_REPEAT', 'SPEECH_PARAMS_FORCE_FRONTEND' (heard everywhere, like a radio) or, without it, 'SPEECH_PARAMS_BEAT'. */ profile?: Hash; /** A setting of the game, 0. */ mode?: number; /** Who it is said to. */ entity?: Entity; }): boolean;
/**
 * Says a line of the game from an entity: the radio on a table, a car.
 * @param entity The vehicle, object or character the voice comes from
 * @param speech What to say, and with which voice. Its fields are below. Bytes made with string.pack still work.
 * @returns True if the line was taken.
 */
declare function PlayAmbientSpeechOnEntity(entity: Entity, speech: { /** The line to say, by its name ('buddy_ch1_warning_reply') or its code. The code is not the one of GetHashKey: give the name. */ line: string; /** The voice: 'Jason', 'Lucia', or the hash of another. */ voice: Hash; /** Which recording of that line; -1: the game chooses. */ variant?: number; /** How it is said: 'SPEECH_PARAMS_STANDARD', 'SPEECH_PARAMS_FORCE', 'SPEECH_PARAMS_ALLOW_REPEAT', 'SPEECH_PARAMS_FORCE_FRONTEND' (heard everywhere, like a radio) or, without it, 'SPEECH_PARAMS_BEAT'. */ profile?: Hash; /** A setting of the game, 0. */ mode?: number; /** Who it is said to. */ entity?: Entity; }): boolean;
/**
 * Plays a movie of the game. Until GetBinkMovieState gives 2, call it on every frame; then the movie goes on by itself.
 * @param movie Number of the movie, from SetBinkMovie.
 */
declare function PlayBinkMovie(movie: number): void;
/**
 * Plays an animation clip on an entity, from an animation object. Load the dictionary first.
 * @param entity The ped or entity to animate.
 * @param anim What to play, and how. Its fields are below. Bytes made with string.pack still work.
 */
declare function PlayEntityScriptedAnim(entity: Entity, anim: { /** The dictionary. Load it first (RequestAnimDict). */ dict: Hash; /** The clip in that dictionary. */ clip: Hash; /** Where it starts, from 0.0 to 1.0. */ start?: number; /** Its speed: 2.0 is twice as fast. */ rate?: number; /** How much it counts against the movement under it, from 0.0 to 1.0. */ weight?: number; /** The bones it moves: 'upperbody_filter' for the upper body, 0 for all. */ filter?: Hash; /** How long it takes to come in, in seconds. */ blendIn?: number; /** How long it takes to leave, in seconds. */ blendOut?: number; /** Stops after that many milliseconds; -1: at its end. */ duration?: number; /** true: it starts again at its end, until StopEntityAnim. */ loop?: boolean; /** true: it keeps its last image, until StopEntityAnim. */ hold?: boolean; /** true: over what the body does, walking included. With filter for the upper body. */ overlay?: boolean; /** The place around which clips made to be played together were recorded: the same for each. The game puts the entity where its clip says. */ origin?: Place; /** With origin: which way the whole scene faces, in degrees. */ heading?: number; }): void;
/**
 * Plays an animation of the face, over whatever the body does.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param animationHash Identifier of the facial animation.
 * @param dictionaryHash Identifier of its animation dictionary.
 */
declare function PlayFacialAnim(ped: Ped, animationHash: Hash, dictionaryHash: Hash): void;
/**
 * Plays a pain sound for a ped. The reason selector accepts codes 0 through 13.
 * @param ped Ped whose speech, audio or path state is used. Supply a live ped handle.
 * @param reason Pain reason selector, 0 through 13 inclusive. The names of the fourteen reasons are not known yet.
 * @param intensity Floating-point strength of the specified effect. Clamping and absolute units are not confirmed yet.
 * @param painOption Additional pain playback switch. Its effect is not confirmed yet.
 */
declare function PlayPain(ped: Ped, reason: number, intensity: number, painOption?: boolean): void;
/**
 * Makes a character say a line of the game, with a given voice.
 * @param ped The speaking character.
 * @param speech What to say, and with which voice. Its fields are below. Bytes made with string.pack still work.
 * @returns True if the line was taken.
 */
declare function PlayPedAmbientSpeechNative(ped: Ped, speech: { /** The line to say, by its name ('buddy_ch1_warning_reply') or its code. The code is not the one of GetHashKey: give the name. */ line: string; /** The voice: 'Jason', 'Lucia', or the hash of another. */ voice: Hash; /** Which recording of that line; -1: the game chooses. */ variant?: number; /** How it is said: 'SPEECH_PARAMS_STANDARD', 'SPEECH_PARAMS_FORCE', 'SPEECH_PARAMS_ALLOW_REPEAT', 'SPEECH_PARAMS_FORCE_FRONTEND' (heard everywhere, like a radio) or, without it, 'SPEECH_PARAMS_BEAT'. */ profile?: Hash; /** A setting of the game, 0. */ mode?: number; /** Who it is said to. */ entity?: Entity; }): boolean;
/**
 * Asks for a created sound to play; it plays once it is prepared.
 * @param soundId Index returned by CreateSound.
 * @param playback Optional: without it, the sound has no place, like those of the menus. Its fields are below. Bytes made with string.pack still work.
 */
declare function PlaySound(soundId: number, playback?: { /** Plays it from this entity, and follows it. */ entity?: Entity; /** Plays it from this place. */ position?: Place; /** As in CreateSound. */ policy?: number; }): void;
/**
 * Plays a scripted ambient speech line created by CreateNewScriptedPedAmbientSpeech, and gives its playback state.
 * @param speechId Identifier of a scripted ambient speech request.
 * @returns Playback state of the line: 1 preparing, 2 playing, 0 over (or no such line).
 */
declare function PlaySoundFromScriptedPedAmbientSpeech(speechId: number): number;
/**
 * Reads the local player index.
 * @returns Local index, or 0 when no local player is available.
 */
declare function PlayerId(): number;
/**
 * Returns the local player's ped handle, or 0 when unavailable.
 * @returns Returns the local player's ped or zero if unavailable. Read it again after a character change.
 */
declare function PlayerPedId(): Ped;
/**
 * Points a scripted camera at a fixed world position.
 * @param camera Live scripted camera handle obtained from camera creation.
 * @param position World position in metres, in x, y, z order.
 */
declare function PointCamAtCoord(camera: Cam, position: Place): void;
/**
 * Aims a scripted camera at an entity with a target offset.
 * @param camera Live scripted camera handle obtained from camera creation.
 * @param entity Current world entity handle.
 * @param offset Displacement along x, y and z in metres, measured from the attachment or target position.
 * @param relative Selects the reference frame for the offset. The exact effect of the two states on each attachment type requires confirmation.
 */
declare function PointCamAtEntity(camera: Cam, entity: Entity, offset: Place, relative: boolean): void;
/**
 * Points the camera at a ped bone with an offset.
 * @param camera Script camera ID.
 * @param ped A ped in the world.
 * @param boneIndex Valid ped bone index.
 * @param offset Target offset.
 * @param relative Apply the offset in relative coordinates.
 */
declare function PointCamAtPedBone(camera: number, ped: Ped, boneIndex: number, offset: Place, relative: boolean): void;
/**
 * Loads a conversation so that it can start.
 * @param conversation The conversation, by its number in the game data.
 * @returns State of its loading; 2 when the conversation does not exist. Not a boolean.
 */
declare function PreloadScriptConversation(conversation: Hash): number;
/**
 * Requests preparation for an audio entry if supported. Music entries support this operation.
 * @param audioEntry Reserved audio entry index from 0 to 31.
 */
declare function PrepareAudioDepotEntry(audioEntry: number): void;
/**
 * Prepares a music event of the game, so that TriggerMusicEventWithHash starts it at once.
 * @param eventHash Hash of a music event of the game (start of PE_HANGOUT_LOOP_MX: 0x68806E25).
 * @returns true once the event is prepared; ask again until true.
 */
declare function PrepareMusicEvent(eventHash: Hash): boolean;
/**
 * Moves the preparation of a created sound forward.
 * @param soundId Index returned by CreateSound.
 */
declare function PrepareSound(soundId: number): void;
/**
 * Changes a portable pickup's collection restriction.
 * @param pickup Pickup record returned by creation. Its visible object can be retrieved separately.
 * @param blocked True suppresses the behaviour. False lifts the restriction.
 * @param alternateCollection Changes which of two collection restrictions the call updates.
 */
declare function PreventCollectionOfPortablePickup(pickup: Entity, blocked: boolean, alternateCollection: boolean): void;
/**
 * Looks up a persistent character by story identity.
 * @param characterHash Persistent story identity name or hash, such as "jason" or "lucia".
 * @returns Persistent record handle, or 0 when unavailable.
 */
declare function QueryPerscharIndexFromHash(characterHash: Hash): Perschar;
/**
 * Queues a move to world coordinates. When the queue drains, it applies the same position update as SetEntityCoordsNoOffset. The meanings of the three switches and the final scalar are not known yet.
 * @param entity Handle of the target entity.
 * @param position Destination in world coordinates (x, y, z).
 * @param optionA First switch. What it changes in the game is not known yet.
 * @param optionB Second switch. What it changes in the game is not known yet.
 * @param optionC Third switch. What it changes in the game is not known yet.
 * @param placementValue Single-precision placement argument. Its unit and valid range are not known yet.
 */
declare function QueueEntityCoordsNoOffset(entity: Entity, position: Place, optionA: boolean, optionB: boolean, optionC: boolean, placementValue: number): void;
/**
 * Queues a graphics property and its floating-point value. The queue accepts up to eight pending pairs.
 * @param propertyKey Key of the graphics property to queue.
 * @param value Floating-point value for this property.
 */
declare function QueueGraphicsProperty(propertyKey: number, value: number): void;
/**
 * Queues construction of a sorted list of local photos.
 * @returns Whether the photo-list request was accepted.
 */
declare function QueueOperationToCreateSortedListOfPhotos(): boolean;
/**
 * Queues a valid nonzero code for the player action in mode 0.
 * @param actionId ID of an existing player action.
 * @param actionCode Nonzero code to validate and queue in mode 0.
 */
declare function QueuePlayerActionCode(actionId: number, actionCode: Hash): void;
/**
 * Queues a validated code for the player action in mode 1.
 * @param actionId ID of an existing player action.
 * @param actionCode Code to validate and queue in mode 1.
 */
declare function QueuePlayerActionCodeAlternate(actionId: number, actionCode: number): void;
/**
 * Passes a nonzero key to the action group manager with the alternate option.
 * @param groupId Existing action group.
 * @param key Lookup key for the selected registry. Its accepted keys are not known yet.
 */
declare function QueuePlayerActionGroupCodeAlternate(groupId: number, key: Hash): void;
/**
 * Gives a vehicle a new random plate, in the style of the game.
 * @param vehicle The vehicle.
 */
declare function RandomizeVehicleNumberPlateText(vehicle: Vehicle): void;
/**
 * Reactivates the slow camera associated with a ped headshot sequence.
 * @param ped Live ped handle.
 * @param optionA First per-ped slow-camera flag. The observed configuration enables it. Its distinct effect is unknown.
 * @param optionB Second per-ped slow-camera flag. The observed configuration enables it. Its distinct effect is unknown.
 */
declare function ReactivatePedHeadshotExecuteSlowcam(ped: Ped, optionA?: boolean, optionB?: boolean): void;
/**
 * Requests an ammunition refill for the character's current weapon.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @returns true when the current weapon is found and the refill operation is issued.
 */
declare function RefillAmmoInCurrentPedWeapon(ped: Ped): boolean;
/**
 * Registers an entity in the ped's perception system.
 * @param ped Current ped handle.
 * @param target Live target entity.
 */
declare function RegisterEntityInPedPerception(ped: Ped, target: Entity): void;
/**
 * Registers targets near a point and can restrict them to players.
 * @param ped Current ped handle.
 * @param position World position.
 * @param radius Positive area radius.
 * @param filterFlags Mask 1 skips classes 1 through 5. Mask 2 keeps players.
 * @param registerAlso Also requests secondary registration if available.
 */
declare function RegisterFilteredTargetsInArea(ped: Ped, position: Place, radius: number, filterFlags: number, registerAlso: boolean): void;
/**
 * Registers hostile targets near the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param radius Radius measured from the supplied centre, in metres.
 * @param targetOption Additional target switch. What each state does is not known yet.
 */
declare function RegisterHatedTargetsAroundPed(ped: Ped, radius: number, targetOption?: boolean): void;
/**
 * Registers hostile targets within a sphere for the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param position World coordinates of the point, in metres.
 * @param radius Radius measured from the supplied centre, in metres.
 * @param targetOption Additional target switch. What each state does is not known yet.
 */
declare function RegisterHatedTargetsInArea(ped: Ped, position: Place, radius: number, targetOption?: boolean): void;
/**
 * Binds a key, a mouse button or a pad button to a command. A command that starts with + also has a counterpart that starts with -, run on release.
 * @param commandName Command name as one word.
 * @param description What the command does, as the player reads it in the Settings menu, in 80 characters at most.
 * @param device 'keyboard', 'mouse_button', 'mouse_wheel' or 'pad_digitalbutton'.
 * @param keyName The default key: 'F6', 'E', 'LMENU' on the keyboard
 */
declare function RegisterKeyMapping(commandName: string, description: string, device: string, keyName: string): void;
/**
 * Accepts a callback type name. Use RegisterNUICallback to install its handler.
 * @param callbackName Name of the callback used by the UI page.
 */
declare function RegisterNuiCallbackType(callbackName: string): void;
/**
 * Stores the resolved ped in shared persistent-character state.
 * @param ped Ped receiving the operation.
 */
declare function RegisterPedWithPerscharManager(ped: Ped): void;
/**
 * Registers a key with the player action manager after checking for an existing entry.
 * @param actionKey 64-bit key in the player action registry.
 */
declare function RegisterPlayerActionKey(actionKey: number | string): void;
/**
 * Registers another ped as a target.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param targetPed Other ped involved in the operation.
 * @param targetOption Additional target switch. What each state does is not known yet. Seen in the game: false.
 */
declare function RegisterTarget(ped: Ped, targetPed: Ped, targetOption?: boolean): void;
/**
 * Requests release of an asynchronous query after its results have been retrieved. The exact time of invalidation is unclear.
 * @param queryId Identifier of the asynchronous query to resolve.
 */
declare function ReleaseAsyncQuery(queryId: number): void;
/**
 * Releases one audio entry reservation and its associated parent set reference.
 * @param audioEntry Reserved audio entry index from 0 to 31.
 */
declare function ReleaseAudioDepotEntry(audioEntry: number): void;
/**
 * Releases a reservation for an audio depot set. Invalid and empty slots are ignored.
 * @param audioSet Reserved audio set index from 0 to 15.
 */
declare function ReleaseAudioDepotSet(audioSet: number): void;
/**
 * Gives a movie back to the game, after StopBinkMovie: its number is free for another one.
 * @param movie Number of the movie, from SetBinkMovie.
 */
declare function ReleaseBinkMovie(movie: number): void;
/**
 * Cancels visibility tracking on a dynamic entity. An entity that does not exist is ignored.
 * @param entity Handle of the target entity.
 */
declare function ReleaseEntityVisibilityTracking(entity: Entity): void;
/**
 * Lifts the forced idle camera state set by ForceIdleCamOff, so the game decides again.
 * @param release true lifts what ForceIdleCamOff imposed.
 */
declare function ReleaseIdleCamForce(release: boolean): void;
/**
 * Updates an interior collection, decrementing the count for a matching entry.
 * @param interiorId Valid interior identifier.
 * @param setKey Key of the interior entity set.
 */
declare function ReleaseInteriorEntitySetReference(interiorId: number, setKey: Hash): void;
/**
 * Releases an active inventory slot. Only slots 0 to 19 enter the release path.
 * @param slot Active slot from zero to nineteen owned by the caller.
 */
declare function ReleaseInventoryRequestSlot(slot: number): void;
/**
 * Releases a volume lock request with the specified release mode.
 * @param lockRequest Identifier returned for a request to lock a volume.
 * @param releaseMode Release mode word. The meanings of the individual mode values are not confirmed yet. Seen in the game: 0, 1.
 */
declare function ReleaseLockVolume(lockRequest: number, releaseMode: number): void;
/**
 * Releases a prepared outfit reference after use.
 * @param outfitRef Binary reference obtained from a completed outfit request, up to 16 bytes. Keep its bytes intact.
 */
declare function ReleaseOutfit(outfitRef: Uint8Array | string): void;
/**
 * Looks up a request token and releases its entry under a lock when valid. A token whose low 16 bits are all set is ignored.
 * @param requestId Token obtained from the corresponding request pool.
 */
declare function ReleaseRequestToken(requestId: number): void;
/**
 * Removes or releases entries associated with an identifier in a scenario-related registry.
 * @param volumeId Existing volume identifying the entries to release.
 */
declare function ReleaseScenarioEntriesForVolume(volumeId: number): void;
/**
 * Releases a fade: the picture comes back if nothing else asks for it.
 * @param requestId The number given to RequestScreenFadeOut.
 * @param durationMs Duration of the fade back in milliseconds.
 */
declare function ReleaseScreenFadeOut(requestId: number, durationMs: number): void;
/**
 * Asks the script context to release an existing binding. It is unclear how long other references remain valid.
 * @param bindingId ID returned when resolving the binding.
 */
declare function ReleaseScriptBinding(bindingId: number): void;
/**
 * Releases a created sound (and its hold on the sound set). Once per successful creation.
 * @param soundId Index returned by CreateSound.
 */
declare function ReleaseSound(soundId: number): void;
/**
 * Releases a reserved sound set. Once per successful reservation.
 * @param soundSetId Index returned by RequestSoundSet.
 */
declare function ReleaseSoundSet(soundSetId: number): void;
/**
 * Takes back a request for a state of the world: the default one returns by itself.
 * @param owner Who asks: any key of yours, always the same.
 * @param zone What the state applies to, such as a race track (0x9F4E7E44: Gellhorn).
 * @param enabled true, as the game does.
 */
declare function ReleaseWorldState(owner: Hash, zone: Hash, enabled: boolean): void;
/**
 * Removes the character's ammunition through an inventory operation.
 * @param ped Character whose equipment or state is being inspected or changed.
 */
declare function RemoveAllPedAmmo(ped: Ped): void;
/**
 * Takes all the weapons of a ped, in hand or put away. Nothing is left on the ground, and the rounds stay.
 * @param ped Ped to disarm.
 */
declare function RemoveAllPedWeapons(ped: Ped): void;
/**
 * Removes shocking events eligible under the ownership option.
 * @param restrictOwner True also checks the entry's ownership before removal.
 */
declare function RemoveAllShockingEvents(restrictOwner?: boolean): void;
/**
 * Removes active events of the specified type. With the filter enabled, only events eligible for individual removal are affected.
 * @param eventOrdinal Internal event ordinal used by this operation.
 * @param requireRemovalFlag true: only those the game marks as removable.
 */
declare function RemoveAllShockingEventsOfType(eventOrdinal: number, requireRemovalFlag: boolean): void;
/**
 * The single-player implementation of this network command leaves attached sticky bombs in place.
 */
declare function RemoveAllStickyBombsFromEntity(): void;
/**
 * Removes the ambient population avoidance restriction associated with a volume.
 * @param volumeId Existing volume identifier for the population restriction.
 */
declare function RemoveAmbientAvoidanceRestriction(volumeId: number): void;
/**
 * Releases a streaming request for the animation dictionary.
 * @param dictHash Name key of an animation dictionary.
 */
declare function RemoveAnimDict(dictHash: Hash): void;
/**
 * Takes a marker off the map.
 * @param blip Number of the map marker.
 */
declare function RemoveBlip(blip: number): void;
/**
 * Removes a circle by matching its center and radius in the list. The effect of these zones is unknown.
 * @param x Center X coordinate.
 * @param y Center Y coordinate.
 * @param radius Radius used when adding the circle.
 */
declare function RemoveCircularZone(x: number, y: number, radius: number): void;
/**
 * Releases the script's streaming request for a clip set.
 * @param clipHash Name key of a movement clip set.
 */
declare function RemoveClipSet(clipHash: Hash): void;
/**
 * Removes a scripted cover point.
 * @param coverId Script identifier of an existing cover point.
 */
declare function RemoveCoverPoint(coverId: number): void;
/**
 * Removes one decal by its handle.
 * @param decal The number AddDecal gave.
 */
declare function RemoveDecal(decal: number): void;
/**
 * Removes surface decals attached to an object.
 * @param object Live world object whose decals should be removed.
 */
declare function RemoveDecalsFromObject(object: Entity): void;
/**
 * Removes decals from the vehicle's surfaces.
 * @param vehicle Live vehicle whose component or surface the operation accesses.
 */
declare function RemoveDecalsFromVehicle(vehicle: Vehicle): void;
/**
 * Removes surface decals within a sphere in world space.
 * @param position World position in metres, in x, y, z order.
 * @param radius Sphere or interaction radius in world metres. Use a nonnegative distance.
 */
declare function RemoveDecalsInRange(position: Place, radius: number): void;
/**
 * Removes the specified dispatch spawn exclusion.
 * @param blockingArea Exclusion slot from 0 through 15. Other indices are ignored.
 */
declare function RemoveDispatchSpawnBlockingArea(blockingArea: number): void;
/**
 * Removes a matching entry from a shared association list and processes the entity reference.
 * @param packedId Identifier passed in packed form. The full field layout is not known yet.
 * @param entity World entity reference.
 */
declare function RemoveEntityFromAssociation(packedId: number | string, entity: Entity): void;
/**
 * Removes the entity from its audio mixing group with the specified fade.
 * @param entity Live world entity whose state is queried or changed.
 * @param fadeOut Fade duration for the mixing change. Zero requests an immediate transition. Time unit is not confirmed yet. Seen in the game: 0.
 */
declare function RemoveEntityFromAudioMixGroup(entity: Entity, fadeOut: number): void;
/**
 * Removes an entity from the rendering mask.
 * @param entity Current world entity handle.
 */
declare function RemoveEntityFromEntityMask(entity: Entity): void;
/**
 * Removes the specified tag if the entity has the required component.
 * @param entity Entity carrying the tag.
 * @param tagHash Key of the tag to remove.
 */
declare function RemoveEntityTag(entity: Entity, tagHash: Hash): void;
/**
 * Removes tracking trails associated with the entity if present.
 * @param entity Valid world entity.
 */
declare function RemoveEntityTrackingTrails(entity: Entity): void;
/**
 * Removes or compacts an entry in the record collection tested by the companion lookup.
 * @param flockId Flock whose collection is changed.
 * @param entryId Identifier of the registry entry.
 */
declare function RemoveFlockEntry(flockId: number, entryId: number): void;
/**
 * Removes a member from an item set.
 * @param itemHandle Member reference as returned by GetIndexedItemInItemSet.
 * @param itemSet Live set handle returned by CreateItemSet. Only destroy or clear a set you own.
 */
declare function RemoveFromItemSet(itemHandle: number, itemSet: number): void;
/**
 * Removes a layer of the world by its name.
 * @param name Name of the layer in the game files, such as 'lo_rtrk_track_basic_loop'
 */
declare function RemoveIpl(name: string): void;
/**
 * Removes a layer of the world.
 * @param iplId The 64-bit identifier of the layer, as text: '0xE527E53C6FD1A159'.
 */
declare function RemoveIplHash(iplId: number | string): void;
/**
 * Removes a model from the event monitor's model list.
 * @param modelId Associated model identifier.
 */
declare function RemoveModelFromEventMonitor(modelId: Hash): void;
/**
 * Removes a matching model hide from the specified area.
 * @param position World position in metres, ordered x, y, z.
 * @param radius Nonnegative distance in metres.
 * @param modelId Model name, or its hash (GetHashKey).
 * @param removeOption Model-region option. Its effect across streaming or reload is not confirmed yet.
 */
declare function RemoveModelHide(position: Place, radius: number, modelId: Hash, removeOption?: boolean): void;
/**
 * Removes a model substitution from the specified area.
 * @param position World position in metres, ordered x, y, z.
 * @param radius Nonnegative distance in metres.
 * @param originalModel Full ID of the original model.
 * @param replacementModel Full ID of the replacement model.
 * @param removeOption Model-region option. Its effect across streaming or reload is not confirmed yet.
 */
declare function RemoveModelSwap(position: Place, radius: number, originalModel: number | string, replacementModel: number | string, removeOption?: boolean): void;
/**
 * Releases a movement asset requested for the ped.
 * @param motionHash Way of moving, by its name or its hash: "normal", "casual", "jogger", "brave", "heavy", "agitated", "nervous", "angry", "furious", "scared", "panic", "dazed", "on_fire", "stealth" or "combat". One the model does not have never loads.
 * @param ped Handle of the target ped.
 */
declare function RemoveMotionTypeAsset(motionHash: Hash, ped: Ped): void;
/**
 * Releases a named particle effect asset requested by the script.
 * @param assetHash Name key of a particle effect asset.
 */
declare function RemoveNamedPtfxAsset(assetHash: Hash): void;
/**
 * Removes an obstacle that characters walk around: they can cross the place again.
 * @param obstacle The number AddNavmeshBlockingObject gave.
 */
declare function RemoveNavmeshBlockingObject(obstacle: number): void;
/**
 * Removes the navigation obstruction registered for the volume.
 * @param volume Handle of a world volume, as returned by a volume creation call.
 */
declare function RemoveNavmeshBlockingVolume(volume: number): void;
/**
 * Removes the named clothing kit from the ped.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param kitHash Clothing kit name or hash available to this ped's model.
 */
declare function RemoveOutfitKitFromPed(ped: Ped, kitHash: Hash): void;
/**
 * Removes the specified particle effect.
 * @param effect Handle of a particle effect created by the script.
 */
declare function RemoveParticleFx(effect: number): void;
/**
 * Removes particle effects within a sphere in world space.
 * @param position World position in metres, in x, y, z order.
 * @param radius Sphere or interaction radius in world metres. Use a nonnegative distance. Seen in the game: 10.
 */
declare function RemoveParticleFxInRange(position: Place, radius: number): void;
/**
 * Removes a registered behavior rule and updates the ped if it was present.
 * @param ped Current ped handle.
 * @param pedRule Rule code recognized by the ped catalog.
 */
declare function RemovePedBehaviourRule(ped: Ped, pedRule: number): void;
/**
 * Removes the Boolean entry associated with this blackboard key.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param key 32-bit blackboard key. Use the same key and value type for subsequent reads or removal.
 */
declare function RemovePedBlackboardBool(ped: Ped, key: Hash): void;
/**
 * Removes the floating-point entry for a blackboard key.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param key 32-bit blackboard key. Use the same key and value type for subsequent reads or removal.
 */
declare function RemovePedBlackboardFloat(ped: Ped, key: Hash): void;
/**
 * Removes the hash-valued blackboard entry for this key.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param key 32-bit blackboard key. Use the same key and value type for subsequent reads or removal.
 */
declare function RemovePedBlackboardHash(ped: Ped, key: Hash): void;
/**
 * Removes the signed integer entry for this blackboard key.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param key 32-bit blackboard key. Use the same key and value type for subsequent reads or removal.
 */
declare function RemovePedBlackboardInt(ped: Ped, key: Hash): void;
/**
 * Removes a script key from the ped's blackboard and its tracking list.
 * @param ped Current ped handle.
 * @param key Hash of the ped's blackboard key.
 */
declare function RemovePedBlackboardScriptEntry(ped: Ped, key: Hash): void;
/**
 * Removes a selected damage pack from the ped directly or through a transition.
 * @param ped Current ped handle.
 * @param damagePackKey Hash of the damage pack applied to the ped.
 * @param fadePack True starts the pack transition, false removes entries directly.
 */
declare function RemovePedDamagePack(ped: Ped, damagePackKey: Hash, fadePack: boolean): void;
/**
 * Removes the defensive area assigned to the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param areaOption Additional area switch. What each state does is not known yet.
 */
declare function RemovePedDefensiveArea(ped: Ped, areaOption?: boolean): void;
/**
 * Removes an emotional preset from the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param presetHash Identifier of the preset appropriate to this action.
 */
declare function RemovePedEmotionalPreset(ped: Ped, presetHash: Hash): void;
/**
 * Removes the ped from its current group when linked.
 * @param ped Handle of an existing ped.
 */
declare function RemovePedFromCurrentGroup(ped: Ped): void;
/**
 * Removes the ped from its current group.
 * @param ped Ped being examined or modified. Use a live ped handle.
 */
declare function RemovePedFromGroup(ped: Ped): void;
/**
 * Removes the ped from the local player's headshot slow camera list.
 * @param ped A ped in the world.
 */
declare function RemovePedFromHeadshotExecuteSlowcam(ped: Ped): void;
/**
 * Requests removal of a ped from its mount.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param mountOptionA Additional mount a switch. What each state does is not known yet.
 * @param mountOptionB Additional mount b switch. What each state does is not known yet.
 */
declare function RemovePedFromMount(ped: Ped, mountOptionA?: boolean, mountOptionB?: boolean): void;
/**
 * Removes an exclusion volume from the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param volumeId Handle of an existing spatial volume.
 * @returns Whether the requested change was accepted.
 */
declare function RemovePedStayOutVolume(ped: Ped, volumeId: number): boolean;
/**
 * Removes the pickup from the world.
 * @param pickup Pickup record returned by creation. Its visible object can be retrieved separately.
 */
declare function RemovePickup(pickup: Entity): void;
/**
 * Removes a prop representation from the minimap.
 * @param propId 64-bit identifier of a minimap prop.
 */
declare function RemovePropFromMinimap(propId: number | string): void;
/**
 * Removes a relationship group created with AddRelationshipGroup. The game's own groups stay.
 * @param groupHash The name or the hash of a group you created.
 */
declare function RemoveRelationshipGroup(groupHash: Hash): void;
/**
 * Releases a scenario streaming asset and returns the release flag.
 * @param scenarioHash Name key of a scenario streaming asset.
 * @returns True when the engine accepts the operation, otherwise false.
 */
declare function RemoveScenarioAsset(scenarioHash: Hash): boolean;
/**
 * Removes the specified scenario blocking area.
 * @param areaId Scenario blocking-area identifier from a successful creation.
 */
declare function RemoveScenarioBlockingArea(areaId: number): void;
/**
 * Clears scenario blocking areas.
 */
declare function RemoveScenarioBlockingAreas(): void;
/**
 * Removes a type from the current script's filter.
 * @param group Queue group, 0 through 8.
 * @param eventType 32-bit event type selected for this group.
 */
declare function RemoveScriptEventType(group: number, eventType: Hash): void;
/**
 * Removes the specified group settings and returns true if the key pair existed.
 * @param recordId Record ID.
 * @param groupId Second key identifying the settings group for this record.
 * @returns Removes the specified group settings and returns true if the key pair existed.
 */
declare function RemoveScriptRecordGroupSettings(recordId: number, groupId: number): boolean;
/**
 * Removes the eligible shocking event identified by its instance ID.
 * @param eventId Instance identifier returned when the shocking event is created.
 * @returns True when an entry was removed.
 */
declare function RemoveShockingEvent(eventId: number): boolean;
/**
 * Clears spawn-blocking areas maintained for shocking events.
 */
declare function RemoveShockingEventSpawnBlockingAreas(): void;
/**
 * Stops watching a state.
 * @param cookie The number given by AddStateBagChangeHandler.
 */
declare function RemoveStateBagChangeHandler(cookie: number): void;
/**
 * Removes a previously registered ped target.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param targetPed Other ped involved in the operation.
 */
declare function RemoveTarget(ped: Ped, targetPed: Ped): void;
/**
 * Removes a previously registered train population rule.
 * @param ruleId Rule ID returned by AddTrainPopulationRule on success.
 */
declare function RemoveTrainPopulationRule(ruleId: number): void;
/**
 * Releases a requested vehicle asset.
 * @param modelId Model name, or its hash (GetHashKey).
 */
declare function RemoveVehicleAsset(modelId: Hash): void;
/**
 * Removes vehicle generators associated with the specified region.
 * @param regionHash Name or hash of an existing generator region.
 */
declare function RemoveVehicleGeneratorsInRegion(regionHash: Hash): void;
/**
 * Removes a part from a vehicle.
 * @param vehicle Number of the vehicle.
 * @param mod The part: its name, for example rim_street_003, or its key, as GetVehicleMod returns it.
 */
declare function RemoveVehicleMod(vehicle: Vehicle, mod: Hash): void;
/**
 * Removes the vehicle's stuck check.
 * @param vehicle Vehicle to inspect or change.
 */
declare function RemoveVehicleStuckCheck(vehicle: Vehicle): void;
/**
 * Removes the selected vehicle window.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param windowIndex Index of a window fitted to the vehicle. Seen in the game: 2, 3.
 */
declare function RemoveVehicleWindow(vehicle: Vehicle, windowIndex: number): void;
/**
 * Removes one key from a volume. The component may be discarded when all its collections are empty.
 * @param volumeId Volume to update.
 * @param entryHash Registered key to remove.
 */
declare function RemoveVolumeEntryByCode(volumeId: number, entryHash: Hash): void;
/**
 * Takes one piece off the weapon a ped holds.
 * @param weaponObject The weapon held: GetCurrentPedWeaponEntityIndex(ped, 0).
 * @param componentHash Name or hash of the piece.
 * @returns true when the game took the request.
 */
declare function RemoveWeaponComponentFromWeaponObject(weaponObject: Entity, componentHash: Hash): boolean;
/**
 * Takes several pieces off the weapon a ped holds, at once.
 * @param weaponObject The weapon held: GetCurrentPedWeaponEntityIndex(ped, 0).
 * @param components Names or hashes of the pieces to take off, 40 at most.
 * @returns true when the game took the request, false without a weapon or with an empty list.
 */
declare function RemoveWeaponComponentsFromWeaponObject(weaponObject: Entity, components: Hash[]): boolean;
/**
 * Takes a weapon from a ped, in hand or put away. Nothing is left on the ground, and the rounds stay.
 * @param ped Ped to take the weapon from.
 * @param weaponHash Name or hash of the weapon, for example weaponspec_pistol_polymer_default.
 */
declare function RemoveWeaponFromPed(ped: Ped, weaponHash: Hash): void;
/**
 * Removes a specific weapon instance from a character's inventory.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @param guid Identifier of one weapon instance in this character's inventory. Pass the four words obtained for that instance.
 * @param reasonHash Reason recorded for the inventory removal. 0xE4DF46D5 is an observed removal reason.
 * @returns The number of the transaction, for GetInventoryTransactionState on the next frames.
 */
declare function RemoveWeaponFromPedByGuid(ped: Ped, guid: Uint8Array | string, reasonHash?: Hash): number;
/**
 * Removes a group code by moving the last entry if needed. The order may change.
 * @param groupId World event group to update.
 * @param code Nonzero code to remove.
 * @returns What this boolean says is not known yet.
 */
declare function RemoveWorldEventGroupCode(groupId: number, code: number): boolean;
/**
 * Switches between the active script camera and the gameplay camera, optionally blending over time.
 * @param render True requests the active script camera. False returns the view to gameplay.
 * @param ease true moves from one view to the other in durationMs
 * @param durationMs Blend duration in milliseconds when enabled. Negative values become zero.
 * @param easePosition Controls whether position should blend. The curve is not confirmed yet.
 * @param option Only when going back to the game's view: true forgets the current request and goes straight back.
 */
declare function RenderScriptCams(render: boolean, ease?: boolean, durationMs?: number, easePosition?: boolean, option?: boolean): void;
/**
 * Requests a vehicle repair.
 * @param vehicle Vehicle to inspect or change.
 */
declare function RepairVehicle(vehicle: Vehicle): void;
/**
 * Builds an incident record linking an entity, a ped, a key and several reporting options.
 * @param entity Entity whose component or state is accessed.
 * @param incidentKey 32-bit integer. Which values are valid is not known yet.
 * @param relatedPed Current world entity handle.
 * @param category 32-bit integer. Which values are valid is not known yet.
 * @param optionA Switch accepting false or true. What it does on its own is not known yet.
 * @param optionB Switch accepting false or true. What it does on its own is not known yet.
 * @param weight Single-precision value. Units and limits are not known yet.
 * @param optionC Switch accepting false or true. What it does on its own is not known yet.
 */
declare function ReportEntityIncidentWithOptions(entity: Entity, incidentKey: number, relatedPed: Entity, category: number, optionA: boolean, optionB: boolean, weight: number, optionC?: boolean): void;
/**
 * Reports that police have spotted the player ped.
 * @param playerPed World ped controlled by the player. Use PlayerPedId().
 * @param reportType Police spotting report selector.
 */
declare function ReportPoliceSpottedPlayer(playerPed: Ped, reportType: number): void;
/**
 * The same request as RequestCollisionAtCoord, under another name.
 * @param position The place in the world.
 */
declare function RequestAdditionalCollisionAtCoord(position: Place): void;
/**
 * Builds an ambient-population request using the same subsystem as avoidance restrictions. The low 13 bits of the last input supply flags.
 * @param volumeId Identifier of the volume the population request will affect.
 * @param firstMask Mask narrowed to the low 29 bits. The individual bit meanings are not known yet.
 * @param secondMask Mask narrowed to the low 29 bits. The individual bit meanings are not known yet.
 * @param recordId Identifier used to select the record. Signed 32-bit input. Which values are valid is not known yet.
 * @param firstFilter First population filter, observed as zero.
 * @param secondFilter Second population filter, observed as zero.
 * @param flags Request flags in the low 13 bits. The operation also sets its own internal flag.
 */
declare function RequestAmbientPopulationRestrictionForVolume(volumeId: number, firstMask: number, secondMask: number, recordId: number, firstFilter: number, secondFilter: number, flags: number): void;
/**
 * Requests asynchronous loading of an animation dictionary.
 * @param dictHash Name key of an animation dictionary.
 */
declare function RequestAnimDict(dictHash: Hash): void;
/**
 * Reserves an audio scene of a reserved set.
 * @param sceneSetIndex Index returned by RequestAudioSceneSet.
 * @param sceneHash Hash of a scene of the set (0xDA7EEA67 of the set 0x1141A368: all the sound of the game).
 * @returns Index of the reserved scene, 0 to 15; -1 if it fails.
 */
declare function RequestAudioScene(sceneSetIndex: number, sceneHash: Hash): number;
/**
 * Reserves a set of audio scenes of the game for this script; a set already reserved is shared.
 * @param sceneSetHash Hash of a set of audio scenes of the game (0x46968AA2: the set whose menu scene lowers the music).
 * @returns Index of the reserved set, 0 to 3; -1 if none is free.
 */
declare function RequestAudioSceneSet(sceneSetHash: Hash): number;
/**
 * Requests the carriable configuration for an entity.
 * @param configHash 32-bit configuration identifier.
 * @param entity World entity affected by the operation.
 */
declare function RequestCarriableConfig(configHash: Hash, entity: Entity): void;
/**
 * Requests streaming of a movement clip set.
 * @param clipHash Name key of a movement clip set.
 */
declare function RequestClipSet(clipHash: Hash): void;
/**
 * Asks for the ground (its collisions) at a place of the world.
 * @param position The place in the world.
 */
declare function RequestCollisionAtCoord(position: Place): void;
/**
 * Requests the credits and reports whether its result code is zero.
 * @param key 32-bit key to compare.
 * @returns Requests the credits and reports whether its result code is zero.
 */
declare function RequestCredits(key: number): boolean;
/**
 * Requests visibility tracking for subsequent queries on the same entity.
 * @param entity Current handle of the world entity to inspect or change.
 */
declare function RequestEntityVisibilityTracking(entity: Entity): void;
/**
 * Puts a layer of the world in place by its name: barriers, scenery, with their collision.
 * @param name Name of the layer in the game files, such as 'lo_rtrk_track_basic_loop'
 */
declare function RequestIpl(name: string): void;
/**
 * Puts a layer of the world in place: barriers, scenery, with their collision.
 * @param iplId The 64-bit identifier of the layer, as text: '0xE527E53C6FD1A159'.
 */
declare function RequestIplHash(iplId: number | string): void;
/**
 * Asks the game to load a model and keeps it loaded for your resource. Loading continues on subsequent frames.
 * @param model Model name or signed/unsigned 32-bit hash from the appropriate catalogue.
 */
declare function RequestModel(model: Hash): void;
/**
 * Requests a model for asynchronous streaming. Poll its loading state before using it.
 * @param modelId Model name, or its hash (GetHashKey).
 */
declare function RequestModel(modelId: Hash): void;
/**
 * Requests the model associated with a known key.
 * @param key Key of the record that identifies the model.
 */
declare function RequestModelByKey(key: number): void;
/**
 * Loads a way of moving for a ped, before SetPedDesiredLocoMotionType.
 * @param motionHash Way of moving, by its name or its hash: "normal", "casual", "jogger", "brave", "heavy", "agitated", "nervous", "angry", "furious", "scared", "panic", "dazed", "on_fire", "stealth", "combat" or "downed" (wounded on the ground). One the model does not have never loads.
 * @param ped Handle of the target ped.
 */
declare function RequestMotionTypeAsset(motionHash: Hash, ped: Ped): void;
/**
 * Asks the game to load a file of particle effects.
 * @param assetHash Name of the effect file, for example scr_act_race_st, or its key.
 */
declare function RequestNamedPtfxAsset(assetHash: Hash): void;
/**
 * Requests an emotional preset for the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param presetHash Identifier of the preset appropriate to this action.
 */
declare function RequestPedEmotionalPreset(ped: Ped, presetHash: Hash): void;
/**
 * Requests a helmet if the ped's transport and outfit allow it. True means the initial checks passed. Fitting may still fail.
 * @param ped A ped on a motorbike.
 * @param helmetOption Pass true.
 * @param helmetKit A kit of GetClothesCatalog('helmets'), or 0 for the usual helmet of the ped.
 * @param firstKitState Pass false.
 * @returns Requests a helmet if the ped's transport and outfit allow it. True means the initial checks passed. Fitting may still fail.
 */
declare function RequestPedHelmetFromKit(ped: Ped, helmetOption: boolean, helmetKit: Hash, firstKitState: boolean): boolean;
/**
 * Requests helmet removal. It can return true for a ped who is already bareheaded.
 * @param ped Current ped handle.
 * @returns Requests helmet removal. It can return true for a ped who is already bareheaded.
 */
declare function RequestPedHelmetRemoval(ped: Ped): boolean;
/**
 * Requests release of a player action group through a separate callback from the one used for individual actions.
 * @param groupId Player action group being released.
 */
declare function RequestPlayerActionGroupRelease(groupId: number): void;
/**
 * Requests release of a player action through a callback. The exact time at which the ID becomes invalid is not confirmed yet.
 * @param actionId ID of the action being released.
 */
declare function RequestPlayerActionRelease(actionId: number): void;
/**
 * Asks for a load of the game, before AddPropSetForVehicle.
 * @param propSetKey 32-bit identifier of a prop-set definition.
 * @returns Boolean request result. Use HasPropSetLoaded2 to check readiness.
 */
declare function RequestPropSet2(propSetKey: Hash): boolean;
/**
 * Fades the screen out to a colour, black by default.
 * @param requestId A positive number of your own, always the same for the same script.
 * @param durationMs Duration of the fade in milliseconds
 * @param red Red of the colour, 0 to 255.
 * @param green Green of the colour.
 * @param blue Blue of the colour.
 * @param option Unknown
 */
declare function RequestScreenFadeOut(requestId: number, durationMs: number, red?: number, green?: number, blue?: number, option?: boolean): void;
/**
 * Loads a texture used by AddDecal, so that it shows at once.
 * @param decalType The texture, by its name or its 32-bit hash.
 */
declare function RequestScriptedDecalTextures(decalType: Hash): void;
/**
 * Reserves a sound set of the game for this script; a set already reserved is shared.
 * @param soundSetHash Hash of a sound set of the game, in lower case (MAP_MENU_SOUNDSET: 0xB08A516C).
 * @param deferLoad false: start loading now.
 * @returns The sound set's index, 0 to 39, or -1. A name the game does not have gives an index too: DoesSoundSetHaveSound tells.
 */
declare function RequestSoundSet(soundSetHash: Hash, deferLoad: boolean): number;
/**
 * Loads a dictionary of pictures of the game, to draw them with DrawSpriteUv.
 * @param dictionary Name of a dictionary of pictures, for example 'blips' (the icons of the map), or its number as a text. The names: pictures.md.
 */
declare function RequestStreamedTxd(dictionary: Hash): void;
/**
 * Asks the specified game script thread to exit.
 * @param threadId ID of a game script thread returned by the thread iterator.
 */
declare function RequestThreadExit(threadId: number): void;
/**
 * Requests loading of a vehicle asset.
 * @param modelId Model name, or its hash (GetHashKey).
 * @param requestFlags Option bits for this operation. The effect of each bit is not confirmed yet.
 */
declare function RequestVehicleAsset(modelId: Hash, requestFlags: number): void;
/**
 * Requests the high-detail model for the vehicle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 */
declare function RequestVehicleHighDetailModel(vehicle: Vehicle): void;
/**
 * Submits a request for a volume channel. Channels outside zero through twenty-four return zero.
 * @param volumeId Volume to process.
 * @param channel Channel index from 0 to 24, used to form a single-bit mask.
 * @param enabled Switch passed to the operation.
 * @returns Unsigned 32-bit result.
 */
declare function RequestVolumeChannel(volumeId: number, channel: number, enabled: boolean): number;
/**
 * Registers a request for a volume, on a channel from 0 to 24, and returns the identifier of the request.
 * @param volumeId Existing volume for the request.
 * @param channel Channel from 0 through 24.
 * @param enabled Option sent with the channel mask.
 * @returns A value of type uint32.
 */
declare function RequestVolumeChannelById(volumeId: number, channel: number, enabled: boolean): number;
/**
 * Registers a spatial record with a selected channel from 0 to 24. An invalid record or channel yields zero.
 * @param volumeId Volume whose shape is used for the request.
 * @param channel Channel from 0 through 24.
 * @param enabled Option sent with the request.
 * @returns A value of type uint32.
 */
declare function RequestVolumeChannelFromShape(volumeId: number, channel: number, enabled: boolean): number;
/**
 * Asks for a state of the world: the game itself puts and removes everything that goes with it, such as the barriers of a race track.
 * @param owner Who asks: any key of yours, always the same.
 * @param zone What the state applies to, such as a race track (0x9F4E7E44: Gellhorn).
 * @param state The state to put in place.
 * @param priority The highest request wins
 * @param immediate true applies it without waiting for the player to be far.
 * @param arg6 Unknown
 * @param duration 0.0: until it is released.
 * @param hours Hours of the day, 0 for all.
 */
declare function RequestWorldState(owner: Hash, zone: Hash, state: Hash, priority: number, immediate: boolean, arg6: boolean, duration: number, hours: number): void;
/**
 * Raises the current script's ambient-ped reservation to the requested total.
 * @param count Requested total, measured in peds. A request below the current reservation leaves the reservation unchanged. The stored count is one byte. Seen in the game: 1.
 */
declare function ReserveAmbientPeds(count: number): void;
/**
 * Adds a positive count to the script's current ambient-ped reservation.
 * @param count Positive number of peds to add to the current reservation. Keep the new total within its byte-sized count. Seen in the game: 1, 2.
 */
declare function ReserveAmbientPedsTotal(count: number): void;
/**
 * Resets the AI melee weapon damage modifier.
 */
declare function ResetAiMeleeWeaponDamageModifier(): void;
/**
 * Removes accumulated dirt from the vehicle.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 */
declare function ResetAllVehicleDirt(vehicle: Vehicle): void;
/**
 * Resets the local player's single assisted route scale to zero.
 */
declare function ResetAssistedMovementRouteScale(): void;
/**
 * Resets both assisted route weights to 0.5 each.
 */
declare function ResetAssistedMovementRouteWeights(): void;
/**
 * Removes all areas that block dispatch spawns.
 */
declare function ResetDispatchSpawnBlockingAreas(): void;
/**
 * Restores the entity's default opacity.
 * @param entity Current handle of the world entity to inspect or change.
 */
declare function ResetEntityAlpha(entity: Entity): void;
/**
 * Restores the calculated maximum health for an entity. Vehicles are skipped.
 * @param entity Valid world entity.
 */
declare function ResetEntityMaxHealth(entity: Entity): void;
/**
 * Resets the gameplay camera heading.
 */
declare function ResetGameplayCamHeading(): void;
/**
 * Resets gameplay camera heading and pitch to their reference values.
 */
declare function ResetGameplayCamHeadingAndPitch(): void;
/**
 * Brings the tilt of the camera of the game back to its usual one.
 */
declare function ResetGameplayCamPitch(): void;
/**
 * Sets one game minute back to 5,000 milliseconds.
 */
declare function ResetMillisecondsPerGameMinute(): void;
/**
 * Resets the exploration mask for the specified minimap layer.
 * @param layerHash Name key selecting a minimap exploration layer. Seen in the game: 0x36548962.
 */
declare function ResetMinimapFow(layerHash: Hash): void;
/**
 * Restores the world zone on the minimap.
 */
declare function ResetMinimapZone(): void;
/**
 * Clears the particle-effect override for the specified name.
 * @param assetHash 32-bit identifier of the particle asset.
 */
declare function ResetParticleFxOverride(assetHash: Hash): void;
/**
 * Restores the ped's default brawling style.
 * @param ped Current ped handle.
 */
declare function ResetPedBrawlingStyle(ped: Ped): void;
/**
 * Clears the ped's gesture animation override.
 * @param ped Current ped handle.
 */
declare function ResetPedGestureAnimationOverride(ped: Ped): void;
/**
 * Restores the health recovery setting from the ped's profile.
 * @param ped Current ped handle.
 */
declare function ResetPedHealthRechargeOverride(ped: Ped): void;
/**
 * Restores the full range of ped health states.
 * @param ped Current ped handle.
 */
declare function ResetPedHealthStateLimits(ped: Ped): void;
/**
 * Clears the ped's last-vehicle association.
 * @param ped Ped being examined or modified. Use a live ped handle.
 */
declare function ResetPedLastVehicle(ped: Ped): void;
/**
 * Removes the maximum pace set by SetPedMaxMoveBlendRatio: the ped moves at the pace of its tasks again.
 * @param ped Handle of the target ped.
 */
declare function ResetPedMaxMoveBlendRatio(ped: Ped): void;
/**
 * Clears the minimum movement blend ratio override for the ped.
 * @param ped Current ped handle.
 */
declare function ResetPedMinMoveBlendRatio(ped: Ped): void;
/**
 * Resets the ped's stamina.
 * @param ped Ped being examined or modified. Use a live ped handle.
 */
declare function ResetPedStamina(ped: Ped): void;
/**
 * Clears the persistent character's alternate position if active.
 * @param perschar Live persistent character handle.
 */
declare function ResetPerscharAlternatePosition(perschar: Entity): void;
/**
 * Resets the persistent character's schedule.
 * @param characterHash Identity of a persistent-character definition. GetPerscharInfoHash reads it from a record.
 */
declare function ResetPerscharSchedule(characterHash: Hash): void;
/**
 * Resets a persistent character's secondary state from 7 to 0 and requests a refresh.
 * @param perschar Persistent character handle.
 */
declare function ResetPerscharSecondaryState(perschar: Entity): void;
/**
 * Resets the player ped's arrest state.
 * @param playerPed World ped controlled by the player. Use PlayerPedId().
 */
declare function ResetPlayerArrestState(playerPed: Ped): void;
/**
 * Clears the player's health recharge override and restores the profile setting.
 * @param player Local player index. Use 0. Only the low byte is read.
 */
declare function ResetPlayerHealthRechargeOverride(player: number): void;
/**
 * Clears the player's simulated movement gait.
 * @param player Local player index returned by GetPlayerIndex().
 */
declare function ResetPlayerInputGait(player: number): void;
/**
 * Restores a record counter to its reference value, which may be nonzero.
 * @param recordId Script record ID.
 * @param counterKey Counter key in the record definition.
 */
declare function ResetScriptRecordCounter(recordId: number, counterKey: Hash): void;
/**
 * Updates a record and may reset its state depending on the option.
 * @param recordId Identifier used to find the record.
 * @param option Selects how the record is reset.
 */
declare function ResetScriptRecordState(recordId: number, option?: boolean): void;
/**
 * Restores the damage multiplier from AI characters to one.
 * @param ped Current ped handle.
 */
declare function ResetTotalPedDamageFromAi(ped: Ped): void;
/**
 * Requests a damage reset for one part.
 * @param vehicle Vehicle to inspect or change.
 * @param componentKey Key of a component fitted to this model.
 */
declare function ResetVehicleComponentDamage(vehicle: Vehicle, componentKey: Hash): void;
/**
 * Gives a group of lights back to the game, after SetVehicleLightGroupOn.
 * @param vehicle The vehicle.
 * @param group The group of lights: 0x7A890C87 neons, 0xE3A0BAC9 high beams, 0xBD3F844B roof lights, 0x3A6B40DB auxiliary lights, 0x9A7EC23C fog lights, 0x964DEABD lights off.
 */
declare function ResetVehicleLightGroup(vehicle: Vehicle, group: Hash): void;
/**
 * Resets the selected vehicle stuck timer.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param timerIndex Selector for the vehicle's stuck timer. Seen in the game: 4.
 */
declare function ResetVehicleStuckTimer(vehicle: Vehicle, timerIndex: number): void;
/**
 * Resets wanted-level difficulty for the player ped.
 * @param playerPed World ped controlled by the player. Use PlayerPedId().
 */
declare function ResetWantedLevelDifficulty(playerPed: Ped): void;
/**
 * Looks up a binding by key in the script context and returns its ID.
 * @param lookupCode Key of the binding to look up.
 * @returns uint32 value.
 */
declare function ResolveScriptBinding(lookupCode: number): number;
/**
 * Resolves a special inventory identifier. The three identifiers from 0xC0000006 to 0xC0000008 pass through unchanged. Unsupported inputs return -1.
 * @param inventoryId Identifies the inventory or entry to resolve.
 * @returns Signed 32-bit integer.
 */
declare function ResolveSpecialInventoryId(inventoryId: number): number;
/**
 * Resumes a timer by shifting its start and deadline by the pause duration. A running timer is left unchanged.
 * @param timerId ID of the paused timer.
 */
declare function ResumeScriptTimer(timerId: number): void;
/**
 * Brings a dead ped back to life, where it lies. On the player, the red screen goes and the game no longer takes them elsewhere.
 * @param ped Ped being examined or modified. Use a live ped handle.
 */
declare function ResurrectPed(ped: Ped): void;
/**
 * Associates the entity with the specified interior for retention.
 * @param entity Live world entity whose state is queried or changed.
 * @param interior Identifier returned by an interior lookup.
 */
declare function RetainEntityInInterior(entity: Entity, interior: number): void;
/**
 * Requests a new task for the world ped attached to a persistent record.
 * @param perschar Persistent-character record, obtained by looking up a character definition or converting a ped.
 */
declare function RetaskPersistentCharacter(perschar: Perschar): void;
/**
 * Restores the ped to maximum health when the game permits healing.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 */
declare function ReviveInjuredPed(ped: Ped): void;
/**
 * Requests revival of a persistent character and reports the result.
 * @param perschar Persistent-character record, obtained by looking up a character definition or converting a ped.
 * @returns Whether the requested change was accepted.
 */
declare function RevivePerschar(perschar: Perschar): boolean;
/**
 * Applies a persistent loot-table override to the entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @param lootTable 32-bit identifier of a loot-table definition. Seen in the game: 1215821373, 1584302644, 1877649644, 168707295, 398909520, 932716534, 937107356, 1163639677, 1856376337, 2123083228.
 * @returns True when the override is accepted.
 */
declare function ScriptOverrideEntityLootTablePermanent(entity: Entity, lootTable: Hash): boolean;
/**
 * Advances the iterator through game script threads.
 * @returns The next game script thread ID, or 0 at the end of iteration.
 */
declare function ScriptThreadIteratorGetNextThreadId(): number;
/**
 * Resets the game script thread iterator to the beginning.
 */
declare function ScriptThreadIteratorReset(): void;
/**
 * Sends a message to the server's loading screen page.
 * @param jsonString JSON text delivered to the loading screen page as the data of a message event.
 * @returns true when the loading screen is still shown, false once it is closed.
 */
declare function SendLoadingScreenMessage(jsonString: string): boolean;
/**
 * Sends a JSON string to the resource's UI page.
 * @param jsonText Serialized JSON for the UI page.
 */
declare function SendNuiMessage(jsonText: string): void;
/**
 * Sets the ped's accuracy modifier against the local player.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param multiplier Accuracy scaling factor. A negative value takes a separate reset path. Seen in the game: 1, 10.
 */
declare function SetAccuracyAgainstLocalPlayerModifier(ped: Ped, multiplier: number): void;
/**
 * Controls whether physics activates as soon as the object is unfrozen.
 * @param object Handle of the world object. Fragment operations require a destructible object.
 * @param enabled True enables the behaviour described here. False clears it.
 */
declare function SetActivateObjectPhysicsAsSoonAsItIsUnfrozen(object: Prop, enabled: boolean): void;
/**
 * Sets the AI melee weapon damage multiplier.
 * @param multiplier Scaling factor for the quantity named by this function. 1 represents unit scale.
 */
declare function SetAiMeleeWeaponDamageModifier(multiplier: number): void;
/**
 * Adjusts player defense against AI.
 * @param player Local player index returned by GetPlayerIndex().
 * @param multiplier Scaling factor for the quantity named by this function. 1 represents unit scale.
 */
declare function SetAiPlayerDefenseModifierAgainstAi(player: number, multiplier: number): void;
/**
 * Adjusts air drag on the player's vehicle.
 * @param player Local player index. The multiplier affects the vehicle currently associated with this player.
 * @param multiplier Air-drag factor, 1 through 50 inclusive. Values outside this range are ignored.
 */
declare function SetAirDragMultiplierForPlayersVehicle(player: number, multiplier: number): void;
/**
 * Requests that neutral ambient peds flee the player this frame.
 * @param playerPed World ped controlled by the player. Use PlayerPedId().
 */
declare function SetAllNeutralRandomPedsFleeThisFrame(playerPed: Ped): void;
/**
 * Requests that ambient peds flee from the player for this frame.
 * @param playerPed World ped controlled by the player. Use PlayerPedId().
 */
declare function SetAllRandomPedsFleeThisFrame(playerPed: Ped): void;
/**
 * Reactivates registered vehicle generator areas.
 */
declare function SetAllVehicleGeneratorsActive(): void;
/**
 * Enables or disables vehicle generators in the box between two world positions.
 * @param minCorner First corner of the axis-aligned world box.
 * @param maxCorner Opposite corner of the world box.
 * @param enabled true enables the stated behaviour, false disables it.
 */
declare function SetAllVehicleGeneratorsActiveInArea(minCorner: Place, maxCorner: Place, enabled: boolean): void;
/**
 * Enables or disables vehicle generators within a volume.
 * @param volume Integer handle identifying an existing volume.
 * @param enabled true enables the stated behaviour, false disables it.
 * @param option Additional option. Its gameplay effect remains unknown.
 */
declare function SetAllVehicleGeneratorsDisabledForVolume(volume: number, enabled: boolean, option?: boolean): void;
/**
 * Changes the character's permission to drop any weapon.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @param enabled true enables this policy for the character. false disables it.
 */
declare function SetAllowAnyWeaponDrop(ped: Ped, enabled: boolean): void;
/**
 * Controls whether the vehicle can explode on contact.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param enabled Enables the behaviour described here. Accepts true or false.
 */
declare function SetAllowVehicleExplodesOnContact(vehicle: Vehicle, enabled: boolean): void;
/**
 * Blocks or unblocks dropping a specific weapon for this ped.
 * @param ped Ped to use.
 * @param weaponHash Nonzero weapon hash.
 * @param allowed False blocks drops for this weapon. True removes this specific restriction.
 */
declare function SetAllowWeaponDrop(ped: Ped, weaponHash: Hash, allowed: boolean): void;
/**
 * Scales pedestrian density on population segments for the current frame.
 * @param multiplier Unitless population multiplier. 1 is normal density and 0 requests suppression for this frame.
 */
declare function SetAmbientPedDensityMultiplierThisFrame(multiplier: number): void;
/**
 * Enables or disables an ambient population channel. Enabling it clears its pending state.
 * @param enabled True requests the enabled state and false the disabled state.
 * @param channel Population channel from zero to three.
 */
declare function SetAmbientPopulationChannelEnabled(enabled: boolean, channel: number): void;
/**
 * Sets the persistent density cap for traffic.
 * @param maximum Persistent density cap as a fraction. 1.0 restores the normal cap.
 */
declare function SetAmbientVehicleDensityLimit(maximum: number): void;
/**
 * Sets the activation state of an ambient audio zone.
 * @param zoneHash Name key of the zone to configure or display.
 * @param enabled True enables the named behavior. False disables it.
 * @param forceUpdate Candidate switch for forcing an immediate audio-zone update.
 */
declare function SetAmbientZoneState(zoneHash: Hash, enabled: boolean, forceUpdate: boolean): void;
/**
 * Requests a clip count for a particular inventory weapon.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @param guid Identifier of one weapon instance in this character's inventory. Pass the four words obtained for that instance.
 * @param rounds Requested number of rounds in the clip. Use a nonnegative count. Capacity and available ammunition can limit it.
 * @returns True when the update succeeds. Read the clip again for the applied count.
 */
declare function SetAmmoInClip(ped: Ped, guid: Uint8Array | string, rounds: number): boolean;
/**
 * Selects a compatible ammunition type for a weapon in the character's inventory.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @param weaponHash Weapon definition name or hash, for example weaponspec_autorifle_special_default.
 * @param ammoType Ammunition definition supported by this weapon. An incompatible type leaves the configuration unchanged.
 */
declare function SetAmmoTypeForPedWeapon(ped: Ped, weaponHash: Hash, ammoType: Hash): void;
/**
 * Selects one of the animal's two wild-state values and refreshes the setting when it changes.
 * @param animal Existing animal ped with the relevant behaviour component.
 * @param wildState Only 0 and 1 are accepted. Which value maps to which behaviour needs confirmation.
 */
declare function SetAnimalIsWild(animal: Ped, wildState: number): void;
/**
 * Sets a Boolean tuning parameter on the animal.
 * @param animal Existing animal ped with the relevant behaviour component.
 * @param boolTuning Boolean tuning index, 0-119. Index 57 occurs. The setting names are not confirmed yet.
 * @param enabled True enables the named setting and false clears it.
 */
declare function SetAnimalTuningBoolParam(animal: Ped, boolTuning: number, enabled: boolean): void;
/**
 * Sets a floating-point tuning parameter on the animal.
 * @param animal Existing animal ped with the relevant behaviour component.
 * @param floatTuning Floating-point tuning index, 0-94. The setting names and units are not confirmed yet.
 * @param tuningValue Value to store. Units and range depend on the selected setting.
 */
declare function SetAnimalTuningFloatParam(animal: Ped, floatTuning: number, tuningValue: number): void;
/**
 * Assigns an armour profile to the ped.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param profileHash The armour, by its name or its hash: "STANDARD_PLAYER_ARMOUR", the usual one, or "LIGHT_ARMOUR". The game has no other.
 */
declare function SetArmourProfile(ped: Ped, profileHash: Hash): void;
/**
 * Sets the armour points remaining in a single body zone.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param armour Armour points assigned to this zone. Read ArmourZoneMax for its capacity.
 * @param zoneIndex Body armour zone index, 0 through 5.
 */
declare function SetArmourZoneHealth(ped: Ped, armour: number, zoneIndex: number): void;
/**
 * Sets a local player assisted route scale between zero and one.
 * @param amount Value from 0 to 1.
 */
declare function SetAssistedMovementRouteScale(amount: number): void;
/**
 * Sets two assisted route weights. Returns true if the route component was found.
 * @param amount Value from 0 to 1.
 * @param amountB Second value clamped between zero and one.
 * @returns Sets two assisted route weights. Returns true if the route component was found.
 */
declare function SetAssistedMovementRouteWeights(amount: number, amountB: number): boolean;
/**
 * Sets the base rank of the selected ped attribute. GetAttributeRank also includes the modifier.
 * @param ped Character whose state or task is being inspected or changed.
 * @param attributeId Attribute index from 0 to 36. The ped must have a record for the selected attribute. Examples: 1, 0, 3, 24.
 * @param baseRank Base rank to assign. The upper limit depends on the attribute. A value of 100 occurs.
 */
declare function SetAttributeBaseRank(ped: Ped, attributeId: number, baseRank: number): void;
/**
 * Sets a floating-point parameter on a compatible audio entry. Supported parameters depend on its type.
 * @param audioEntry Reserved audio entry index from 0 to 31.
 * @param parameterHash Hash of a parameter supported by the entry type.
 * @param value Floating-point parameter value.
 */
declare function SetAudioDepotEntryFloat(audioEntry: number, parameterHash: Hash, value: number): void;
/**
 * Sets an integer parameter on a compatible audio entry. Unknown keys may be ignored.
 * @param audioEntry Reserved audio entry index from 0 to 31.
 * @param parameterHash Hash of a parameter supported by the entry type.
 * @param value New integer value.
 */
declare function SetAudioDepotEntryInt(audioEntry: number, parameterHash: Hash, value: number): void;
/**
 * Changes a numbered switch on the audio service. Unsigned selectors of 85 or more bypass the update.
 * @param flagIndex Audio flag index from zero through eighty-four.
 * @param enabled Switch passed to the operation.
 */
declare function SetAudioFlagByIndex(flagIndex: number, enabled: boolean): void;
/**
 * Sets a numeric variable on an audio scene.
 * @param sceneIndex Reserved audio scene index, from 0 to 15.
 * @param variableHash Key of the variable in the scene.
 * @param value New floating-point value for the variable.
 */
declare function SetAudioSceneVariable(sceneIndex: number, variableHash: Hash, value: number): void;
/**
 * Opens a movie of the game: an advert, a TV programme, the news, an arcade game, a video of the phone. It is ready half a second to a second later, when GetBinkMovieState gives 2.
 * @param movie The movie, by its name or its hash: movies.md has the 796 of them, for example "TV/INFO_SWMP".
 * @param ownCopy True opens it once more when it is open already
 * @param option Role unknown: the game leaves it false.
 * @param variant Role unknown: leave 0, Macca refuses the rest.
 * @param secondOption Role unknown: the game leaves it false.
 * @param startSeconds Where to start, in seconds
 * @returns The number of the movie, 0 to 7, or -1 when the game does not open it: no movie of that name, or eight are open already.
 */
declare function SetBinkMovie(movie: Hash, ownCopy?: boolean, option?: boolean, variant?: number, secondOption?: boolean, startSeconds?: number): number;
/**
 * Moves a movie of the game to a place: 0.0 plays it again, or makes a loop.
 * @param movie Number of the movie, from SetBinkMovie.
 * @param percentage The place, from 0.0, its beginning, to 100.0, its end.
 */
declare function SetBinkMovieTime(movie: number, percentage: number): void;
/**
 * Enables or clears a boolean override on a map blip. The third argument supplies the overridden state.
 * @param blipId Handle of the map blip to update.
 * @param enabled True applies the override and false removes it.
 * @param value Boolean state to use while the override is active.
 * @returns True when the documented test succeeds, otherwise false.
 */
declare function SetBlipBooleanOverride(blipId: number, enabled: boolean, value: boolean): boolean;
/**
 * Moves a map marker to a world position and reports acceptance.
 * @param blip Handle of a map marker, as returned when a marker is created.
 * @param position World-space location as x, y and z in metres.
 * @returns True when the engine accepts the operation, otherwise false.
 */
declare function SetBlipCoords(blip: number, position: Place): boolean;
/**
 * Enables or clears an integer override on a map blip and reports whether the blip was resolved.
 * @param blipId Handle of the map blip to update.
 * @param enabled True applies the override and false removes it.
 * @param value Integer override to use when enabled.
 * @returns True when the documented test succeeds, otherwise false.
 */
declare function SetBlipIntegerOverride(blipId: number, enabled: boolean, value: number): boolean;
/**
 * Gives a map marker a name of your own.
 * @param blip Number of the map marker.
 * @param name The name shown on the map.
 * @returns false when the marker does not exist.
 */
declare function SetBlipName(blip: number, name: string): boolean;
/**
 * Gives a map marker a name, taken from the texts of the game.
 * @param blip Number of the map marker.
 * @param textKey Name of a text of the game, or its key.
 */
declare function SetBlipNameFromTextFile(blip: number, textKey: Hash): void;
/**
 * Uses the designated player's display name as the marker label.
 * @param blip Handle of a map marker, as returned when a marker is created.
 * @param playerIndex Player number used for the displayed name. Only the low byte is consumed.
 */
declare function SetBlipNameToPlayerName(blip: number, playerIndex: number): void;
/**
 * Shows on the minimap and the map the route to a blip.
 * @param blip The blip to go to.
 * @param shown true: the route to it shows
 * @returns Nothing.
 */
declare function SetBlipRoute(blip: Blip, shown: boolean): void;
/**
 * The colour of the route to this blip, COLOR_OBJECTIVE by default.
 * @param blip The blip.
 * @param color A colour of the game's display, by its name or its hash: COLOR_RED...
 * @returns Nothing.
 */
declare function SetBlipRouteColour(blip: Blip, color: Hash): void;
/**
 * Sets the display scale of a map blip and reports success.
 * @param blip Handle of the map blip to resize.
 * @param scale Dimensionless size multiplier.
 * @returns Whether the blip scale update succeeded.
 */
declare function SetBlipScale(blip: number, scale: number): boolean;
/**
 * Sets horizontal and vertical blip scale separately. Returns false for a missing blip.
 * @param blip An existing map blip.
 * @param xScale Horizontal scale.
 * @param yScale Vertical scale.
 * @returns Sets horizontal and vertical blip scale separately. Returns false for a missing blip.
 */
declare function SetBlipScale2D(blip: number, xScale: number, yScale: number): boolean;
/**
 * Changes the icon of a map marker.
 * @param blip Handle of an existing blip. The update can be queued.
 * @param spriteHash Icon hash. Zero leaves the blip unchanged.
 * @param spriteOption True also sets the name from the icon hash. Use false to keep a custom name.
 */
declare function SetBlipSprite(blip: number, spriteHash: Hash, spriteOption?: boolean): void;
/**
 * Keeps a ped on the task given by the script: ambient events no longer interrupt it. The setting stays through the next tasks, until it is set to false.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param enabled true blocks reactions to ambient events, false allows them.
 */
declare function SetBlockingOfNonTemporaryEvents(ped: Ped, enabled: boolean): void;
/**
 * Sets non-temporary event blocking for ambient peds for the current frame.
 * @param enabled True enables the described behavior, false clears it.
 */
declare function SetBlockingOfNonTemporaryEventsForAmbientPedsThisFrame(enabled: boolean): void;
/**
 * Controls whether the boat is anchored.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param anchored Holds the boat at anchor. Accepts true or false.
 */
declare function SetBoatAnchor(vehicle: Vehicle, anchored: boolean): void;
/**
 * Sets the anchor distance used by a boat at low detail.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param distance Distance requested by the operation, in metres.
 */
declare function SetBoatLowLodAnchorDistance(vehicle: Vehicle, distance: number): void;
/**
 * Controls whether a boat remains anchored while the player is driving.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param anchored Holds the boat at anchor. Accepts true or false.
 * @param anchorOption Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function SetBoatRemainsAnchoredWhilePlayerIsDriver(vehicle: Vehicle, anchored: boolean, anchorOption?: boolean): void;
/**
 * Controls whether the boat sinks when wrecked.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param enabled Enables the behaviour described here. Accepts true or false.
 */
declare function SetBoatSinksWhenWrecked(vehicle: Vehicle, enabled: boolean): void;
/**
 * Applies a breakout archetype to an eligible scene entity and returns the operation's result code. Zero is returned for an ineligible entity.
 * @param entity World entity being inspected or acted on. Use a current entity handle.
 * @param archetypeKey Identifier selecting the breakout archetype. Accepted keys are not confirmed yet.
 * @returns Operation result code, or zero when unavailable.
 */
declare function SetBreakoutArchetype(entity: Entity, archetypeKey: number): number;
/**
 * Activates or deactivates a script camera.
 * @param cam Integer camera handle returned by CreateCamera.
 * @param active true activates the camera, false leaves it inactive.
 */
declare function SetCamActive(cam: Cam, active: boolean): void;
/**
 * Activates the destination camera and interpolates from a second camera.
 * @param toCamera Destination scripted camera, activated by this call.
 * @param fromCamera Source scripted camera, distinct from the destination.
 * @param durationMs Duration in milliseconds. Seen in the game: 500, 2000, 8000.
 * @param positionCurve Interpolation curve selector applied to the position channel. Accepted selectors are 0-41. Seen in the game: 4, 5, 21.
 * @param rotationCurve Interpolation curve selector for orientation and related channels. Accepted selectors are 0-41. Seen in the game: 21.
 */
declare function SetCamActiveWithInterp(toCamera: Cam, fromCamera: Cam, durationMs: number, positionCurve: number, rotationCurve: number): void;
/**
 * Controls whether a scripted camera determines the minimap heading.
 * @param camera Live scripted camera handle obtained from camera creation.
 * @param enabled True enables the named behaviour and false disables it.
 */
declare function SetCamControlsMiniMapHeading(camera: Cam, enabled: boolean): void;
/**
 * Moves a script camera to world coordinates.
 * @param cam Integer camera handle returned by CreateCamera.
 * @param position World position in x, y and z, in metres.
 */
declare function SetCamCoord(cam: Cam, position: Place): void;
/**
 * Sets the far clipping distance of a scripted camera.
 * @param camera Live scripted camera handle obtained from camera creation.
 * @param distance Distance in world metres.
 */
declare function SetCamFarClip(camera: Cam, distance: number): void;
/**
 * Sets the camera's depth-of-field focus distance.
 * @param camera Live scripted camera handle obtained from camera creation.
 * @param distance Distance in world metres. Seen in the game: 0.5, 1.
 */
declare function SetCamFocusDistance(camera: Cam, distance: number): void;
/**
 * Sets the field of view of a scripted camera in degrees.
 * @param camera Live scripted camera handle obtained from camera creation.
 * @param fov Field of view in degrees, clamped to 1-130 inclusive. Seen in the game: 30, 32.5, 68.
 */
declare function SetCamFov(camera: Cam, fov: number): void;
/**
 * Sets motion blur strength for a scripted camera.
 * @param camera Live scripted camera handle obtained from camera creation.
 * @param blurStrength Motion blur strength, clamped to the interval 0-100. Seen in the game: 0.
 */
declare function SetCamMotionBlurStrength(camera: Cam, blurStrength: number): void;
/**
 * Sets the near clipping distance of a scripted camera.
 * @param camera Live scripted camera handle obtained from camera creation.
 * @param distance Near clipping distance in metres, with a minimum of 0.01. Seen in the game: 0.05.
 */
declare function SetCamNearClip(camera: Cam, distance: number): void;
/**
 * Applies position, rotation and field of view to a scripted camera with optional interpolation.
 * @param camera Camera handle returned at creation.
 * @param position World position in metres, in x, y, z order.
 * @param rotation Euler rotation in degrees about x, y and z.
 * @param fov Camera field of view in degrees.
 * @param durationMs Duration in milliseconds. Seen in the game: 0.
 * @param positionCurve Interpolation curve selector applied to the position channel. Accepted selectors are 0-41. Seen in the game: 21, 30.
 * @param rotationCurve Interpolation curve selector for orientation and related channels. Accepted selectors are 0-41. Seen in the game: 21.
 * @param rotationOrder Euler axis order. A value of 2 has been observed.
 * @param updateWhenInstant Marks position and orientation for an immediate update when the transition duration is zero. All observed calls set it to true.
 * @param interpolationOption Option passed when setting up the interpolating camera. All observed calls use false. The visual difference is not confirmed yet.
 */
declare function SetCamParams(camera: Cam, position: Place, rotation: Place, fov: number, durationMs: number, positionCurve: number, rotationCurve: number, rotationOrder: number, updateWhenInstant?: boolean, interpolationOption?: boolean): void;
/**
 * Sets the Euler orientation of a script camera.
 * @param cam Integer camera handle returned by CreateCamera.
 * @param rotation Euler angles in degrees. The z component is heading at rotation order 2.
 * @param rotationOrder Euler order index, 0-5. Use the same order for reading and writing. Order 2 is observed. The axis sequence per index is not confirmed yet. Default is 2.
 */
declare function SetCamRot(cam: Cam, rotation: Place, rotationOrder?: number): void;
/**
 * Controls whether the vehicle's ground clearance can be adjusted.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param enabled Enables the behaviour described here. Accepts true or false.
 */
declare function SetCanAdjustGroundClearance(vehicle: Vehicle, enabled: boolean): void;
/**
 * Allows or prevents automatic vaulting over the entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @param enabled True enables the behaviour described here. False clears it.
 */
declare function SetCanAutoVaultOnEntity(entity: Entity, enabled: boolean): void;
/**
 * Allows or prevents climbing on the entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @param enabled True enables the behaviour described here. False clears it.
 */
declare function SetCanClimbOnEntity(entity: Entity, enabled: boolean): void;
/**
 * Requests opening or closing of a vehicle cargo compartment.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param open Requests the open state. Accepts true or false.
 * @param immediate Requests an immediate transition. Accepts true or false.
 * @param compartmentIndex Selector for the cargo compartment. Seen in the game: -1.
 */
declare function SetCargoCompartmentOpen(vehicle: Vehicle, open: boolean, immediate: boolean, compartmentIndex: number): void;
/**
 * Changes the pickup light on a carriable entity.
 * @param carriable Handle of an entity that supports carrying.
 * @param enabled True enables the behaviour described here. False clears it. Seen in the game: 0, 1.
 */
declare function SetCarriablePickupLight(carriable: Entity, enabled: boolean): void;
/**
 * Changes the intensity of active cinematic camera shakes.
 * @param amplitude Shake intensity.
 */
declare function SetCinematicCamShakeAmplitude(amplitude: number): void;
/**
 * Sets the game calendar date. January is represented by month zero.
 * @param day Day of the month, starting at 1. Use a valid day for the chosen month and year.
 * @param month Zero-based month, 0 for January through 11 for December.
 * @param year Calendar year from 1970 through 2499 inclusive.
 */
declare function SetClockDate(day: number, month: number, year: number): void;
/**
 * Sets the in-game clock to the supplied hour, minute and second.
 * @param hours Hour from 0 to 23. An invalid component prevents the entire time update.
 * @param minutes Minutes from 0 to 59, with no automatic carry.
 * @param seconds Seconds from 0 to 59. A valid update resets milliseconds to zero.
 * @param prepare True also reports the forward time jump, crossing midnight if needed. False sets the time directly.
 */
declare function SetClockTime(hours: number, minutes: number, seconds: number, prepare: boolean): void;
/**
 * Sets the clock from a day phase, either directly or by advancing time.
 * @param dayPhase Day phase to convert, unit not confirmed yet.
 * @param advance True to advance, false to set directly.
 */
declare function SetClockTimeFromDayPhase(dayPhase: number, advance: boolean): void;
/**
 * Writes one floating-point combat parameter on the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param combatIndex What to set, by its number: numbers.md says what 55 of them are.
 * @param combatValue New value for this parameter. The unit depends on combatIndex. Seen in the game: 0.1, -1, 40, 30.
 */
declare function SetCombatFloat(ped: Ped, combatIndex: number, combatValue: number): void;
/**
 * Requests controller vibration for a duration and strength.
 * @param controlGroup Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route.
 * @param durationMs Requested vibration duration. Milliseconds are the expected unit. The scale and maximum still need a timed test. Use a nonnegative duration.
 * @param intensity Strength in steps of 1/256. Use 0 through 256. Values above 256 discard the request.
 */
declare function SetControlShake(controlGroup: number, durationMs: number, intensity: number): void;
/**
 * Injects an action value into the next frame of input.
 * @param controlGroup Input group index. Group 0 is used for the cutscene skip action.
 * @param controlHash Action name or hash, for example "input_skip_cutscene".
 * @param controlValue Input strength: 1.0 for a full press, -1.0 to 1.0 for a stick axis.
 * @returns true if the control input was accepted for the next frame, otherwise false.
 */
declare function SetControlValueNextFrame(controlGroup: number, controlHash: Hash, controlValue: number): boolean;
/**
 * Sets ragdoll friction for a dead ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param friction Friction coefficient for the body. Its accepted range is not confirmed yet.
 */
declare function SetCorpseRagdollFriction(ped: Ped, friction: number): void;
/**
 * Allows or stops the police officers that the game creates by itself, and the points where it puts them.
 * @param enabled true lets police officers appear in the streets, false does not.
 */
declare function SetCreateRandomCops(enabled: boolean): void;
/**
 * Sets two weather types and their transition weight.
 * @param fromWeather The weather it starts from.
 * @param toWeather The weather it goes to.
 * @param blend How far the change is, from 0.0 (the first) to 1.0 (the second).
 * @param frozen True holds the weather progression. False releases it.
 */
declare function SetCurrWeatherState(fromWeather: Hash, toWeather: Hash, blend: number, frozen: boolean): void;
/**
 * Scales weapon damage received from players. A value of 0.5 halves it and 2 doubles it. Negative values are treated as zero.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param multiplier Scaling factor for the quantity named by this function. 1 represents unit scale.
 */
declare function SetCurrentDefenseAgainstPlayersModifier(ped: Ped, multiplier: number): void;
/**
 * Selects the vehicle weapon available to the character's current seat.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @param vehicleWeapon Definition hash of a weapon supported by the vehicle seat. Zero requests clearing the selection when the seat supports it.
 * @returns true when the seat accepts the selection or the clear request.
 */
declare function SetCurrentPedVehicleWeapon(ped: Ped, vehicleWeapon: Hash): boolean;
/**
 * Equips a weapon from the ped's inventory.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param weaponHash Weapon definition name or 32-bit hash from the weapons catalogue.
 * @param equipNow true requests immediate equipping. The weapon must be owned. Default is true.
 */
declare function SetCurrentPedWeapon(ped: Ped, weaponHash: Hash, equipNow?: boolean): void;
/**
 * Selects the custom dispatch response for the player's specified law incident.
 * @param playerPed Current player character, normally PlayerPedId().
 * @param responseHash Custom dispatch response key. Zero is used as well as named responses. Examples: 0, 1194638847, 625949657.
 * @param incidentKey Law incident lookup key for this player. Zero selects the current entry.
 */
declare function SetCustomLawDispatchResponse(playerPed: Ped, responseHash: Hash, incidentKey: number): void;
/**
 * Assigns the decision profile used for the ped's reactions.
 * @param ped Ped whose reaction, profile or event history is used.
 * @param profile How it answers what happens around it, by its name or its hash: values.md has the 26 of them, for example "timid", "aggressive", "law" (the police) or "empty" (nothing makes it react).
 */
declare function SetDecisionMaker(ped: Ped, profile: Hash): void;
/**
 * Restores the ped's default decision profile.
 * @param ped Ped whose reaction, profile or event history is used.
 */
declare function SetDecisionMakerToDefault(ped: Ped): void;
/**
 * Scales directional traffic for the current frame.
 * @param multiplier Unitless population multiplier. 1 is normal density and 0 requests suppression for this frame.
 */
declare function SetDirectionalVehicleDensityMultiplierThisFrame(multiplier: number): void;
/**
 * Disables or restores breaking on a destructible object.
 * @param object Handle of the world object. Fragment operations require a destructible object.
 * @param disabled True suppresses the behaviour. False lifts the restriction. Seen in the game: 1.
 */
declare function SetDisableBreaking(object: Prop, disabled: boolean): void;
/**
 * Disables or restores damage to an object's destructible fragments.
 * @param object Handle of the world object. Fragment operations require a destructible object.
 * @param disabled True suppresses the behaviour. False lifts the restriction. Seen in the game: 1.
 */
declare function SetDisableFragDamage(object: Prop, disabled: boolean): void;
/**
 * Controls whether a scripted scene can trigger a wanted action.
 * @param playerPed Ped controlled by the player. Obtain it with PlayerPedId().
 * @param enabled true inhibits the wanted action, false allows it.
 */
declare function SetDisablePlayerWantedLevel(playerPed: Ped, enabled: boolean): void;
/**
 * Keeps the full physics of a vehicle that is far from the player.
 * @param vehicle Vehicle to act on. Use the actual vehicle handle.
 * @param disabled true keeps its full physics, false lets the game simplify it again.
 */
declare function SetDisableSuperdummy(vehicle: Vehicle, disabled?: boolean): void;
/**
 * Controls suppression of engine fires on the vehicle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param disabled Suppresses the behaviour described here. Accepts true or false.
 */
declare function SetDisableVehicleEngineFires(vehicle: Vehicle, disabled: boolean): void;
/**
 * Controls suppression of fuel-tank damage on the vehicle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param disabled Suppresses the behaviour described here. Accepts true or false.
 */
declare function SetDisableVehiclePetrolTankDamage(vehicle: Vehicle, disabled: boolean): void;
/**
 * Controls suppression of fuel-tank fires on the vehicle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param disabled Suppresses the behaviour described here. Accepts true or false.
 */
declare function SetDisableVehiclePetrolTankFires(vehicle: Vehicle, disabled: boolean): void;
/**
 * Controls player entry when the vehicle is locked for that player.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param enabled Enables the behaviour described here. Accepts true or false.
 */
declare function SetDontAllowPlayerToEnterVehicleIfLockedForPlayer(vehicle: Vehicle, enabled: boolean): void;
/**
 * Sends an option mask and a switch to a door. The effect of each option is not confirmed yet.
 * @param doorId Door identifier.
 * @param flags Mask of actions to change.
 * @param enabled Requested state for the selection, polarity not confirmed yet.
 */
declare function SetDoorActionFlags(doorId: number | string, flags: number | string, enabled: boolean): void;
/**
 * Controls whether a particular door can break away.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param doorIndex Index of a door fitted to this model. Available doors depend on the vehicle.
 * @param enabled Enables the behaviour described here. Accepts true or false.
 */
declare function SetDoorAllowedToBeBrokenOff(vehicle: Vehicle, doorIndex: number, enabled: boolean): void;
/**
 * Locks a door of the map, or frees it: a police station, a bank, a house for sale. Neither a player, nor a ped, nor a vehicle goes through.
 * @param door The door: doors.md has the 3,570 of the map, and GetDoors those around a place.
 * @param locked true: closed and locked. false: free, even if the game locks it by itself. nil: it goes back to the game, as it was.
 * @param alone true: only this leaf. Without it, the other leaf of the same entrance follows.
 */
declare function SetDoorLocked(door: Hash, locked?: boolean, alone?: boolean): void;
/**
 * Opens a door of the map by as much as you say, and frees it if it was locked: a barrier, the shutter of a garage, a vault left open.
 * @param door The door: doors.md has the 3,570 of the map, and GetDoors those around a place.
 * @param ratio 1.0: wide open. 0.5: half open. 0.0: closed, not locked. -1.0: wide open on the other side. nil: it goes back to the game.
 * @param alone true: only this leaf. Without it, the other leaf of the same entrance follows.
 */
declare function SetDoorOpen(door: Hash, ratio?: number, alone?: boolean): void;
/**
 * Draws the next texts from a place in the world.
 * @param x X world coordinate.
 * @param y Y world coordinate.
 * @param z Z world coordinate.
 * @param unused The previous game had a fourth argument: it does nothing.
 */
declare function SetDrawOrigin(x: number, y: number, z: number, unused?: number): void;
/**
 * Clamps an input scalar to -100 through 100 for an entity on a render target. The flag selects replacement or addition to the previous value. The stored value is clamped again to -100 through 0.
 * @param targetIndex Render target slot, 0 through 7. The sentinel -1 resolves to the empty identifier.
 * @param entity Handle of the target entity.
 * @param offset Offset for this entity, the total stays between minus one hundred and zero.
 * @param replace True replaces the stored value. False adds to it.
 */
declare function SetDrawTargetEntityOffset(targetIndex: number, entity: Entity, offset: number, replace: boolean): void;
/**
 * Changes the cruise speed for the driver's current task.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param speed Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command. Seen in the game: 100.
 */
declare function SetDriveTaskCruiseSpeed(ped: Ped, speed: number): void;
/**
 * Changes how the ped drives during its current driving task.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param drivingStyle How to drive: add the numbers of numbers.md together, for example 1 (stops for cars) + 128 (stops at the lights).
 */
declare function SetDriveTaskDrivingStyle(ped: Ped, drivingStyle: number): void;
/**
 * Sets the ped's driving ability.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param ability Driving ability from 0 to 1 inclusive. Out-of-range values are ignored.
 */
declare function SetDriverAbility(ped: Ped, ability: number): void;
/**
 * Sets driving aggressiveness for the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param aggressiveness Driving aggressiveness from 0 to 1 inclusive. Values outside this range are ignored. Seen in the game: 1, 0.9, 0.95.
 */
declare function SetDriverAggressiveness(ped: Ped, aggressiveness: number): void;
/**
 * Adjusts the ped's racing behaviour.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param multiplier Racing modifier from 0 to 1 inclusive. Out-of-range values are ignored.
 */
declare function SetDriverRacingModifier(ped: Ped, multiplier: number): void;
/**
 * Controls the bound-ankle state.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param enabled true enables the named behaviour or flag. false clears it.
 */
declare function SetEnableBoundAnkles(ped: Ped, enabled: boolean): void;
/**
 * Enables or removes handcuffs. When the last option is true, only the physical restraint is requested.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param enabled true enables the named behaviour or flag. false clears it.
 * @param physicsOnly true: the physical constraint only
 */
declare function SetEnableHandcuffs(ped: Ped, enabled: boolean, physicsOnly: boolean): void;
/**
 * Turns slipstreaming on or off for every vehicle: one that follows another closely goes faster.
 * @param enabled true turns it on, false off.
 */
declare function SetEnableVehicleSlipstreaming(enabled: boolean): void;
/**
 * Sets the entity's opacity.
 * @param entity Current handle of the world entity to inspect or change.
 * @param alpha Opacity, from 0 (invisible) to 255 (opaque).
 * @param alphaOption Pass false. With true, a vehicle disappears whatever the opacity.
 */
declare function SetEntityAlpha(entity: Entity, alpha: number, alphaOption?: boolean): void;
/**
 * Sets the angular velocity of a dynamic entity.
 * @param entity Entity to resolve.
 * @param angularVelocity Angular velocity vector, unit not confirmed yet.
 */
declare function SetEntityAngularVelocity(entity: Entity, angularVelocity: Place): void;
/**
 * Gives the caller control of the entity for the mission.
 * @param entity Current handle of the world entity to inspect or change.
 * @param hostOption Mission ownership option forwarded when an existing claim is reassigned. Its effect on each host type is not confirmed yet. Seen in the game: 1, 0.
 * @param takeOwnership Allows control to be transferred from a previous owner.
 */
declare function SetEntityAsMissionEntity(entity: Entity, hostOption: boolean, takeOwnership: boolean): void;
/**
 * Shows a movie of the game on the screen of an object: a television that works in a bar, an advert in a shop window.
 * @param entity A television, a computer screen: an object with a screen.
 * @param screen 0, its only screen.
 * @param movie The number SetBinkMovie gave, or -1 to take the movie off.
 * @returns true when the object takes the movie. Some take it and stay black: see the notes.
 */
declare function SetEntityBinkMovie(entity: Entity, screen: number, movie: number): boolean;
/**
 * Enables or disables damage to the entity.
 * @param entity World entity to inspect or modify.
 * @param canBeDamaged true permits damage, false suppresses it.
 */
declare function SetEntityCanBeDamaged(entity: Entity, canBeDamaged: boolean): void;
/**
 * Changes whether the specified relationship group can damage the entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @param allowDamage True permits damage from the group. False installs a group exclusion.
 * @param relationshipGroup 32-bit key of the relationship group acting as a damage source.
 */
declare function SetEntityCanBeDamagedByRelationshipGroup(entity: Entity, allowDamage: boolean, relationshipGroup: Hash): void;
/**
 * Controls targeting of this entity without line of sight.
 * @param entity Current handle of the world entity to inspect or change.
 * @param enabled True enables the behaviour described here. False clears it.
 */
declare function SetEntityCanBeTargetedWithoutLos(entity: Entity, enabled: boolean): void;
/**
 * Sets or clears each selected carrying flag on the entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @param carryMask Bitmask of carrying flags. Bits 0 through 60 participate. Meanings of individual bits are not confirmed yet. Seen in the game: 8, 131072, 0x8008159E, 0x80081596.
 * @param enabled True enables the behaviour described here. False clears it. Seen in the game: 1, 0.
 */
declare function SetEntityCarryingFlag(entity: Entity, carryMask: number | string, enabled: boolean): void;
/**
 * Replaces the entity's carrying flags with the low 61 bits of the mask.
 * @param entity Valid world entity.
 * @param carryMask Complete carrying mask with 61 usable bits.
 */
declare function SetEntityCarryingMask(entity: Entity, carryMask: number | string): void;
/**
 * Changes collision handling for the entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @param collisionEnabled True enables collision handling. False disables it. Seen in the game: 0, 1.
 * @param keepPhysics When disabling collision on an object, true preserves the active physics component. False allows it to be deactivated. Seen in the game: 0.
 * @param completeDisable Chooses the stronger disabling path when collisionEnabled is false. The effect depends on entity class. Seen in the game: 0.
 */
declare function SetEntityCollision(entity: Entity, collisionEnabled: boolean, keepPhysics: boolean, completeDisable: boolean): void;
/**
 * Changes the collision state using the complete-suppression path.
 * @param entity Current handle of the world entity to inspect or change.
 * @param collisionEnabled True enables collision handling. False disables it. Seen in the game: 0, 1.
 * @param keepPhysics When disabling collision on an object, true preserves the active physics component. False allows it to be deactivated. Seen in the game: 0.
 */
declare function SetEntityCompletelyDisableCollision(entity: Entity, collisionEnabled: boolean, keepPhysics: boolean): void;
/**
 * Moves an entity to a world position, with the bottom of its model at that height (SET_ENTITY_COORDS of the game, four options and a number).
 * @param entity Current handle of the world entity to inspect or change.
 * @param position World position in metres. z is where the bottom of the model goes, not its pivot: see the notes.
 * @param keepTasks true: a ped keeps its gesture, its walk and its order through the move. false, the default, ends them: moved at each frame, it never starts a gesture
 * @param moveOptionB Placement switch forwarded with the move. Its independent effect has not been isolated. Seen in the game: 1, 0.
 * @param moveOptionC Placement switch forwarded with the move. Its independent effect has not been isolated. Seen in the game: 1.
 * @param moveOptionD Placement switch forwarded with the move. Its independent effect has not been isolated. Seen in the game: 1, 0.
 * @param placementValue Additional placement scalar. -1 is used in calls. Its unit and other useful values are not confirmed yet. Seen in the game: -1.
 */
declare function SetEntityCoords(entity: Entity, position: Place, keepTasks?: boolean, moveOptionB?: boolean, moveOptionC?: boolean, moveOptionD?: boolean, placementValue?: number): void;
/**
 * Sets the entity's world position and heading together.
 * @param entity Current handle of the world entity to inspect or change.
 * @param position World position in metres, ordered x, y, z.
 * @param heading Heading around the vertical axis, in degrees.
 * @param moveOptionA Placement switch forwarded with the move. Its independent effect has not been isolated. Seen in the game: 0.
 * @param moveOptionB Placement switch forwarded with the move. Its independent effect has not been isolated. Seen in the game: 1.
 * @param placementValue Additional placement scalar. -1 is used in calls. Its unit and other useful values are not confirmed yet. Seen in the game: -1.
 */
declare function SetEntityCoordsAndHeading(entity: Entity, position: Place, heading: number, moveOptionA?: boolean, moveOptionB?: boolean, placementValue?: number): void;
/**
 * Sets world position and heading without the usual placement offset.
 * @param entity Current handle of the world entity to inspect or change.
 * @param position World position in metres, ordered x, y, z.
 * @param heading Heading around the vertical axis, in degrees.
 * @param keepTasks true: a ped keeps its gesture, its walk and its order through the move. false, the default, ends them: moved at each frame, it never starts a gesture
 * @param moveOptionB Placement switch forwarded with the move. Its independent effect has not been isolated. Seen in the game: 1.
 * @param placementValue Additional placement scalar. -1 is used in calls. Its unit and other useful values are not confirmed yet. Seen in the game: -1.
 */
declare function SetEntityCoordsAndHeadingNoOffset(entity: Entity, position: Place, heading: number, keepTasks?: boolean, moveOptionB?: boolean, placementValue?: number): void;
/**
 * Moves an entity: its pivot goes exactly to the position given.
 * @param entity Use an existing vehicle, ped or object.
 * @param position Each horizontal coordinate must be strictly between -32768 and 32768. At or below -200, the game can recalculate height from X and Y. A move of more than 20 units can use a different path for a ped.
 * @param keepTasks true: a ped keeps its gesture, its walk and its order through the move. false, the default, ends them: moved at each frame, it never starts a gesture
 * @param optionB true resets several internal states. What it looks like is still to be confirmed.
 * @param optionC true probably makes the orientation of a character match its heading again after the move.
 * @param optionD Leave 0.0: it only counts for a vehicle, with no known effect.
 */
declare function SetEntityCoordsNoOffset(entity: Entity, position: Place, keepTasks?: boolean, optionB?: boolean, optionC?: boolean, optionD?: number): void;
/**
 * Changes fire suppression for the entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @param disabled True suppresses the behaviour. False lifts the restriction.
 */
declare function SetEntityDisableFire(entity: Entity, disabled: boolean): void;
/**
 * Changes whether the entity participates in dynamic simulation.
 * @param entity Current handle of the world entity to inspect or change.
 * @param dynamic True requests dynamic behaviour. False clears it. Seen in the game: 1, 0.
 */
declare function SetEntityDynamic(entity: Entity, dynamic: boolean): void;
/**
 * Applies a switch to matching entity entries, filtered by type and an optional key.
 * @param entity World entity to resolve.
 * @param typeCode Identifies the requested record type. Signed 32-bit input. Which values are valid is not known yet.
 * @param enabled Switch passed to the operation.
 * @param filterKey Key that filters the selected records. Unsigned integer input. Which values are valid is not known yet.
 */
declare function SetEntityEntriesEnabledByTypeAndKey(entity: Entity, typeCode: number, enabled: boolean, filterKey: number): void;
/**
 * Builds a number list for an entity entry. Nonnegative values use decimal notation. Minus one skips a position and minus two inserts special text.
 * @param entity World entity to resolve.
 * @param entryKey Text entry key.
 * @param alternateFormat Changes the list separator.
 * @param numberA Number at position 1 in the list.
 * @param numberB Number at position 2 in the list.
 * @param numberC Number at position 3 in the list.
 * @param numberD Number at position 4 in the list.
 * @param numberE Number at position 5 in the list.
 * @param numberF Number at position 6 in the list.
 * @param numberG Number at position 7 in the list.
 * @param numberH Number at position 8 in the list.
 */
declare function SetEntityEntryNumberListText(entity: Entity, entryKey: number, alternateFormat: boolean, numberA: number, numberB: number, numberC: number, numberD: number, numberE: number, numberF: number, numberG: number, numberH: number): void;
/**
 * Replaces an entity entry's text with the label found for a key. An unknown key produces empty text.
 * @param entity Valid world entity.
 * @param entryIndex Zero-based index in the entity's text list.
 * @param textHash Hash of a registered text label.
 */
declare function SetEntityEntryTextByHash(entity: Entity, entryIndex: number, textHash: Hash): void;
/**
 * Starts a fade-in for the entity.
 * @param entity Current handle of the world entity to inspect or change.
 */
declare function SetEntityFadeIn(entity: Entity): void;
/**
 * Iterates the low 60 bits of a mask and applies the switch to the selected indices of a dynamic entity.
 * @param entity World entity reference.
 * @param mask Bit mask supplied to the operation. Individual flag meanings are not known yet.
 * @param enabled Switch passed to the operation.
 */
declare function SetEntityFlagsFromMask(entity: Entity, mask: number | string, enabled: boolean): void;
/**
 * Lets a role of a conversation speak from an entity: a radio, a car.
 * @param conversation The conversation, by its name or its hash.
 * @param role Who speaks: a role of the conversation.
 * @param entity The vehicle, object or character the voice comes from.
 */
declare function SetEntityForNullConvPed(conversation: Hash, role: Hash, entity: Entity): void;
/**
 * Sets or clears the entity's fully looted state.
 * @param entity Current handle of the world entity to inspect or change.
 * @param looted True marks the entity fully looted. False clears the mark.
 */
declare function SetEntityFullyLooted(entity: Entity, looted: boolean): void;
/**
 * Enables or disables gravity on the entity.
 * @param entity World entity to inspect or modify.
 * @param hasGravity true enables gravity for the entity.
 */
declare function SetEntityHasGravity(entity: Entity, hasGravity: boolean): void;
/**
 * Sets the entity's heading in degrees.
 * @param entity World entity to inspect or modify.
 * @param heading Heading in degrees. One full turn is 360.
 */
declare function SetEntityHeading(entity: Entity, heading: number): void;
/**
 * Sets an entity's health in hit points.
 * @param entity A character or an object. Vehicles are ignored: see SetVehicleBodyHealth and SetVehicleEngineHealth.
 * @param health The health points wanted, never negative (ignored otherwise). Depending on the character, its maximum limits the request or rises with it.
 * @param sourceEntity Source used only for a decrease handled as damage. Zero leaves the source empty.
 * @param optionA true respects the protection of a character: when it has one, zero is refused and the loss does not count as damage.
 * @param optionB true counts the loss as damage, false sets the health directly. To kill a ped, false: see the notes.
 */
declare function SetEntityHealth(entity: Entity, health: number, sourceEntity?: Entity, optionA?: boolean, optionB?: boolean): void;
/**
 * Updates a record associated with an entity, a key and a ped. Calls associated with a law incident supply the player ped as the third argument.
 * @param entity Entity linked to the report.
 * @param incidentKey Key of the incident to update.
 * @param ped Ped to associate with the record. A null handle is handled.
 */
declare function SetEntityIncidentPed(entity: Entity, incidentKey: number, ped: Ped): void;
/**
 * Enables or clears invincibility for the entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @param invincible True requests invincibility. False clears the request. Seen in the game: 0, 1.
 */
declare function SetEntityInvincible(entity: Entity, invincible: boolean): void;
/**
 * Changes whether the entity receives targeting priority.
 * @param entity Current handle of the world entity to inspect or change.
 * @param enabled True enables the behaviour described here. False clears it.
 */
declare function SetEntityIsTargetPriority(entity: Entity, enabled: boolean): void;
/**
 * Turns the entity's lights on or off.
 * @param entity Current handle of the world entity to inspect or change.
 * @param enabled True enables the behaviour described here. False clears it. Seen in the game: 1, 0.
 */
declare function SetEntityLightsEnabled(entity: Entity, enabled: boolean): void;
/**
 * Changes the entity's request for collision data.
 * @param entity Current handle of the world entity to inspect or change.
 * @param loadCollision True requests collision loading for this entity, false clears the flag. Seen in the game: 1, 0.
 */
declare function SetEntityLoadCollisionFlag(entity: Entity, loadCollision: boolean): void;
/**
 * Offsets the point used to lock on to this entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @param offset Displacement from the reference origin along its axes, in metres.
 */
declare function SetEntityLockonPointOffset(entity: Entity, offset: Place): void;
/**
 * Sets how far the entity is drawn, in metres.
 * @param entity The object, vehicle or character to set.
 * @param lodDistance How far it is drawn, in metres. 0 to 65535.
 */
declare function SetEntityLodDist(entity: Entity, lodDistance: number): void;
/**
 * Sets the maximum health of a supported entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @param maxHealth Maximum health in hit points. Negative values are ignored.
 */
declare function SetEntityMaxHealth(entity: Entity, maxHealth: number): void;
/**
 * Disables collisions between a specific pair of entities.
 * @param entity Current handle of the world entity to inspect or change.
 * @param otherEntity Handle of the second entity in the pair.
 * @param pairOption Selects how the pair restriction is registered. Its lifetime is not confirmed yet. Seen in the game: 0, 1.
 */
declare function SetEntityNoCollisionEntity(entity: Entity, otherEntity: Entity, pairOption?: boolean): void;
/**
 * Changes whether weapon impact decals are suppressed on the entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @param disabled True suppresses the behaviour. False lifts the restriction.
 */
declare function SetEntityNoWeaponDecals(entity: Entity, disabled: boolean): void;
/**
 * Restricts damage to the player as a source when enabled.
 * @param entity Current handle of the world entity to inspect or change.
 * @param enabled True enables the behaviour described here. False clears it. Seen in the game: 0.
 */
declare function SetEntityOnlyDamagedByPlayer(entity: Entity, enabled: boolean): void;
/**
 * Restricts damage to one relationship group when enabled.
 * @param entity Current handle of the world entity to inspect or change.
 * @param enabled True enables the behaviour described here. False clears it.
 * @param relationshipGroup 32-bit key of the relationship group acting as a damage source.
 */
declare function SetEntityOnlyDamagedByRelationshipGroup(entity: Entity, enabled: boolean, relationshipGroup: Hash): void;
/**
 * Replaces the entity's damage protection flags.
 * @param entity Current handle of the world entity to inspect or change.
 * @param proofMask 32-bit combination of damage protections. Use a known mask or read the current mask before editing. 2 is fire
 * @param extraProof Controls one additional protection independently of the packed mask. Seen in the game: 0, 1.
 */
declare function SetEntityProofs(entity: Entity, proofMask: number, extraProof: boolean): void;
/**
 * Sets the entity's Euler rotation using the requested rotation order.
 * @param entity World entity to inspect or modify.
 * @param rotation Euler angles in degrees. The z component is heading at rotation order 2.
 * @param rotationOrder Euler order index, 0-5. Use the same order for reading and writing. Order 2 is observed. The axis sequence per index is not confirmed yet. Default is 2.
 * @param checkDead Life-state check flag. true is the observed setting. Its exact effect is not confirmed yet. Default is true.
 */
declare function SetEntityRotation(entity: Entity, rotation: Place, rotationOrder?: number, checkDead?: boolean): void;
/**
 * Aligns an entity parallel to the line between two points.
 * @param entity Current handle of the world entity to inspect or change.
 * @param startPoint World coordinates of the start of the segment, in metres.
 * @param endPoint World coordinates of the end of the segment, in metres.
 * @param alignmentOption Additional orientation switch. The effect of changing it is not confirmed yet. Seen in the game: 0.
 */
declare function SetEntityRotationParallelToLine(entity: Entity, startPoint: Place, endPoint: Place, alignmentOption?: boolean): void;
/**
 * Turns the screen of an object on or off.
 * @param entity An object with a screen.
 * @param on true: on. false: off, the screen is black.
 */
declare function SetEntityScreenOn(entity: Entity, on: boolean): void;
/**
 * Controls whether the entity waits motionless for collision data.
 * @param entity Current handle of the world entity to inspect or change.
 * @param freezeWhileLoading True requests a freeze while collision data is pending. Seen in the game: 1.
 */
declare function SetEntityShouldFreezeWaitingOnCollision(entity: Entity, freezeWhileLoading: boolean): void;
/**
 * Applies a switch and a mask to an entity. Bits 2 through 5 select additional processing paths.
 * @param entity Entity to resolve.
 * @param enabled Switch passed to the operation, exact effect not confirmed yet.
 * @param flags Targeting mask, bits two through five select additional processing.
 */
declare function SetEntityTargetingOptions(entity: Entity, enabled: boolean, flags: number): void;
/**
 * Assigns a threat tier to this entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @param tier Threat tier, 0 through 3. The meaning of each tier is not confirmed yet. Seen in the game: 2.
 * @param threatOption Additional switch applied with the selected tier. Its effect is not confirmed yet. Seen in the game: 0.
 */
declare function SetEntityThreatTier(entity: Entity, tier?: number, threatOption?: boolean): void;
/**
 * Applies a tint index when both the tint and the required entity component exist.
 * @param entity Valid world entity.
 * @param tintIndex Existing tint index in the catalog.
 */
declare function SetEntityTintIndex(entity: Entity, tintIndex: number): void;
/**
 * Sets the entity's world velocity in metres per second.
 * @param entity Current handle of the world entity to inspect or change.
 * @param velocity World-space velocity along x, y and z in metres per second.
 */
declare function SetEntityVelocity(entity: Entity, velocity: Place): void;
/**
 * Sets the requested velocity only when linear velocity is exactly zero. Ignores a zero velocity request.
 * @param entity Live entity handle.
 * @param velocity Requested linear velocity along the three world axes.
 */
declare function SetEntityVelocityIfStationary(entity: Entity, velocity: Place): void;
/**
 * Shows or hides the entity.
 * @param entity World entity to inspect or modify.
 * @param visible true shows the entity, false hides it.
 */
declare function SetEntityVisible(entity: Entity, visible: boolean): void;
/**
 * Updates tracking for a key in the current context and forwards the activation request.
 * @param key Key to add to or remove from tracking.
 * @param enabled True requests the enabled state and false the disabled state.
 */
declare function SetEventGroupTrackingEnabled(key: number, enabled: boolean): void;
/**
 * Selects a registered tracking profile for a ped.
 * @param ped Ped whose reaction, profile or event history is used.
 * @param trackerProfile Configuration identifier looked up in the tracker profile list.
 * @param trackerSlot Tracker slot on the ped. The four slots are numbered 0 through 3.
 */
declare function SetEventTrackerForPed(ped: Ped, trackerProfile: Hash, trackerSlot: number): void;
/**
 * Controls whether other characters ignore the player character.
 * @param playerPed Ped controlled by the player. Obtain it with PlayerPedId().
 * @param enabled true makes other characters ignore the player.
 */
declare function SetEveryoneIgnorePlayer(playerPed: Ped, enabled: boolean): void;
/**
 * Toggles explosive ammunition for the selected game player.
 * @param playerIndex Player slot, encoded in the low byte. Use 0 for the local player. 255 denotes an unassigned player.
 * @param enabled True enables the named setting and false clears it.
 */
declare function SetExplosiveAmmo(playerIndex: number, enabled: boolean): void;
/**
 * Toggles incendiary ammunition for the selected game player.
 * @param playerIndex Player slot, encoded in the low byte. Use 0 for the local player. 255 denotes an unassigned player.
 * @param enabled True enables the named setting and false clears it.
 */
declare function SetFireAmmo(playerIndex: number, enabled: boolean): void;
/**
 * Sets the bait used in a fishing interaction.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param baitSlot Bait slot selector. Slots 0 and 1 follow distinct update paths.
 * @param baitId64 Opaque 64-bit bait value preserved by the task. Its source and full format are not confirmed yet.
 * @returns true when the operation reports success, otherwise false.
 */
declare function SetFishingBait(ped: Ped, baitSlot: number, baitId64: number | string): boolean;
/**
 * Moves the streaming focus onto a world entity.
 * @param entity Live world entity whose state is queried or changed.
 */
declare function SetFocusEntity(entity: Entity): void;
/**
 * Moves the streaming focus to a position with an expected velocity.
 * @param position World-space location as x, y and z in metres.
 * @param velocity Velocity vector used to anticipate streaming around the focus. The time base is not confirmed yet.
 */
declare function SetFocusPosAndVel(position: Place, velocity: Place): void;
/**
 * Submits a position and strength for the object system for the current frame.
 * @param position World position in metres, ordered x, y, z.
 * @param influence Scalar combined with the frame's world position. Unit is not confirmed yet.
 */
declare function SetForceObjectThisFrame(position: Place, influence: number): void;
/**
 * Controls forced engine damage from projectile hits.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param enabled Enables the behaviour described here. Accepts true or false.
 */
declare function SetForceVehicleEngineDamageByBullet(vehicle: Vehicle, enabled: boolean): void;
/**
 * Controls automatic assignment of formation positions in the group.
 * @param group Script group handle from CreateGroup or GetPedGroupIndex.
 * @param enabled true enables the named behaviour or flag. false clears it. Seen in the game: true.
 */
declare function SetFormationAutoAssignPosition(group: Group, enabled: boolean): void;
/**
 * Turns a script of the game off or on for as long as this resource runs: a challenge of the game that starts over your race, for example.
 * @param program The script of the game, by its name or its hash.
 * @param enabled false turns it off
 * @returns true. An error when this script has not been checked or the game cannot do without it.
 */
declare function SetGameScriptEnabled(program: Hash, enabled: boolean): boolean;
/**
 * Stores a transition code. Zero, one and two occur before resuming play, death and arrest respectively. The effect of other codes is unknown.
 * @param stateCode Code selecting a state. The full mapping is not known yet.
 */
declare function SetGameStateTransitionCode(stateCode: number): void;
/**
 * Changes a text of the game for this player, wherever the game shows it: a line of the pause menu, a place on the map, a prompt. It lasts as long as this resource runs.
 * @param label The text of the game to change, by the name of its label or its hash. In the F8 console, gametexts tells the hash of the last texts the game showed.
 * @param text Your text, 500 bytes at most, written as the game writes its own. nil gives back the one of the game.
 * @returns True when the game knows this label right now. False is not a refusal: the text of a mission is only known once the mission is loaded, and yours is kept for it.
 */
declare function SetGameText(label: Hash, text?: string): boolean;
/**
 * Replaces the day of the month in a 32-bit timestamp and writes it back. Days start at 1.
 * @param timestamp Packed timestamp in seconds since 1970.
 * @param dayOfMonth Day of the month starting at 1.
 * @returns timestamp (integer) - Updated timestamp.
 */
declare function SetGameTimestampDayOfMonth(timestamp: number, dayOfMonth?: number): number;
/**
 * Replaces the hour component of a caller-owned timestamp. Supply an hour from 0 to 23.
 * @param timestamp Packed timestamp in seconds since 1970.
 * @param hour Hour from 0 to 23.
 * @returns timestamp (integer) - Updated timestamp.
 */
declare function SetGameTimestampHours(timestamp: number, hour: number): number;
/**
 * Replaces the minute component of a caller-owned timestamp. Supply a minute from 0 to 59.
 * @param timestamp Packed timestamp in seconds since 1970.
 * @param minute Minute from 0 to 59.
 * @returns timestamp (integer) - Updated timestamp.
 */
declare function SetGameTimestampMinutes(timestamp: number, minute: number): number;
/**
 * Replaces the month in a 32-bit timestamp and writes it back. January is 0 and December is 11.
 * @param timestamp Packed timestamp in seconds since 1970.
 * @param month Month from 0 to 11.
 * @returns timestamp (integer) - Updated timestamp.
 */
declare function SetGameTimestampMonth(timestamp: number, month?: number): number;
/**
 * Replaces the seconds component of a packed timestamp in place. Use seconds 0 through 59.
 * @param timestamp Packed timestamp in seconds since 1970.
 * @param seconds Seconds from 0 to 59.
 * @returns timestamp (integer) - Updated timestamp.
 */
declare function SetGameTimestampSeconds(timestamp: number, seconds: number): number;
/**
 * Replaces the calendar year in a 32-bit timestamp and writes it back. Supply a full year such as 1970.
 * @param timestamp Packed timestamp in seconds since 1970.
 * @param year Full calendar year.
 * @returns timestamp (integer) - Updated timestamp.
 */
declare function SetGameTimestampYear(timestamp: number, year?: number): number;
/**
 * Selects the base view mode for the gameplay camera.
 * @param mode Gameplay camera view mode, 0, 1 or 2. A scripted override can affect the effective view.
 */
declare function SetGameplayCamBaseViewMode(mode: number): void;
/**
 * Turns the camera of the game around the player.
 * @param heading Angle from the direction of the player or the vehicle, in degrees
 * @param pitch Tilt of the view, in degrees: 0.0 is level, above zero looks up, below zero looks down.
 */
declare function SetGameplayCamRelativeHeading(heading: number, pitch?: number): void;
/**
 * Turns the camera of the game around the player and tilts it, both at once.
 * @param heading In degrees, from the way the player faces: 0.0 is right behind them.
 * @param pitch In degrees: below zero looks down, -3.0 almost straight ahead.
 * @param adjustment How it gets there: 1.0 goes at once. The other values are not tried.
 */
declare function SetGameplayCamRelativeHeadingAndPitch(heading: number, pitch: number, adjustment: number): void;
/**
 * Changes the amplitude of the current gameplay-camera shake.
 * @param amplitude Relative shake amplitude, without a distance unit. A maximum is not confirmed yet.
 */
declare function SetGameplayCamShakeAmplitude(amplitude: number): void;
/**
 * Shows on the minimap and the map a line that goes straight from one of your points to the next, or hides it.
 * @param shown true: the line shows
 * @returns Nothing.
 */
declare function SetGpsCustomRouteRender(shown: boolean): void;
/**
 * Shows on the minimap and the map the route through your points, in order and by the roads, with the distance left; or hides it.
 * @param shown true: the route is worked out and drawn
 * @returns Nothing. An error without any point.
 */
declare function SetGpsMultiRouteRender(shown: boolean): void;
/**
 * Overrides one of two local GPS settings. Only zero and one are accepted.
 * @param selector Select zero or one.
 * @param value Local value overriding the fallback.
 */
declare function SetGpsRouteSetting(selector: number, value: number): void;
/**
 * Selects the group's formation if the formation identifier resolves.
 * @param group Script group handle from CreateGroup or GetPedGroupIndex.
 * @param formationId How the group walks, by its number: numbers.md has them, for example 0 (loose).
 */
declare function SetGroupFormation(group: Group, formationId: number): void;
/**
 * Sets three spacing parameters for the group formation.
 * @param group Handle of the group whose formation should change.
 * @param spacingA Additional spacing a parameter. Its interpretation and accepted range are not confirmed yet.
 * @param spacingB Additional spacing b parameter. Its interpretation and accepted range are not confirmed yet.
 * @param spacingC Additional spacing c parameter. Its interpretation and accepted range are not confirmed yet.
 */
declare function SetGroupFormationSpacing(group: Entity, spacingA: number, spacingB: number, spacingC: number): void;
/**
 * Stores a keyed 32-bit integer in a group's parameter table.
 * @param groupId Identifier used to select the group.
 * @param parameterKey Key identifying the parameter within its group.
 * @param value Signed 32-bit integer in position 3. What exactly it is for is not known yet.
 */
declare function SetGroupIntParameter(groupId: number, parameterKey: number, value: number): void;
/**
 * Sets the separation distance used by a ped group.
 * @param group Script group handle from CreateGroup or GetPedGroupIndex.
 * @param separationRange Group separation distance, in metres.
 */
declare function SetGroupSeparationRange(group: Group, separationRange: number): void;
/**
 * Specifies a region to receive high-detail streaming.
 * @param center World-space location as x, y and z in metres.
 * @param radius Search or effect radius in metres, measured from the center. Seen in the game: 0.5.
 */
declare function SetHdArea(center: Place, radius: number): void;
/**
 * Sets the ped's health recovery multiplier.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param multiplier Scaling factor for the quantity named by this function. 1 represents unit scale. Seen in the game: 1.
 */
declare function SetHealthRechargeMultiplier(ped: Ped, multiplier: number): void;
/**
 * Enables or disables the vehicle's horn.
 * @param vehicle Handle of the vehicle whose audio behavior is affected.
 * @param enabled True enables the named behavior. False disables it.
 */
declare function SetHornEnabled(vehicle: Vehicle, enabled: boolean): void;
/**
 * Hides one HUD component without a loop, until told otherwise.
 * @param component the HUD component, from 0 (the root) to 124
 * @param hidden true hides it until it is set back to false or the resource stops
 */
declare function SetHudComponentHidden(component: number, hidden: boolean): void;
/**
 * Sets an inverse kinematics target for indices 1, 3 and 4. Only 3 and 4 use the supplied blend times in milliseconds.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param ikIndex Inverse-kinematics effector index.
 * @param entity World entity used as the target or attachment reference.
 * @param boneId Skeleton bone identifier. GetPedBoneIndex resolves this identifier for a given skeleton.
 * @param offset Translation in the local frame, in metres.
 * @param flags Bit mask for this operation. The accepted combinations are only partially known.
 * @param blendInMs Time to blend in the target, in milliseconds, time scale awaits confirmation.
 * @param blendOutMs Time to blend out the target, in milliseconds, time scale awaits confirmation.
 */
declare function SetIkTarget(ped: Ped, ikIndex: number, entity: Entity, boneId: number, offset: Place, flags: number, blendInMs: number, blendOutMs: number): void;
/**
 * Blocks or unblocks one path for creating immediate law responses. Other conditions still apply.
 * @param lawBlock True blocks this creation path. False removes only this restriction.
 */
declare function SetImmediateLawResponseBlocked(lawBlock: boolean): void;
/**
 * Overrides a floating-point law-response setting for a selected record in state 1. The flag controls an additional eligibility check.
 * @param incidentId ID of an active incident.
 * @param value Response setting in unknown units.
 * @param override Extra check option, exact effect not confirmed yet.
 */
declare function SetIncidentResponseValue(incidentId: number, value: number, override: boolean): void;
/**
 * Keeps a button for one control during this frame: the other actions of the game on the same button are off.
 * @param controlGroup The control group: 2 for the menus, 0 for the player.
 * @param controlHash The control, by its name, for example input_frontend_accept.
 */
declare function SetInputExclusive(controlGroup: number, controlHash: Hash): void;
/**
 * Sets the dirt level inside the vehicle. Values outside 0-1 are ignored.
 * @param vehicle Live vehicle whose component or surface the operation accesses.
 * @param dirtFraction Interior dirt fraction, 0.0 clean to 1.0 at the upper limit.
 */
declare function SetInteriorDirtLevel(vehicle: Vehicle, dirtFraction: number): void;
/**
 * Switches scripted speech suppression for the ped.
 * @param ped Ped whose speech, audio or path state is used. Supply a live ped handle.
 * @param disabled True applies the named audio suppression. False lifts it. Seen in the game: false, true.
 */
declare function SetIsScriptedSpeechDisabled(ped: Ped, disabled: boolean): void;
/**
 * Goes on to the next movement with the object in the hand: a sip, a bite, a drag, putting it away.
 * @param ped The character who holds an object (TaskItemInteraction).
 * @param move The next movement, by its name: 'smoke_cigar_drag_a'.
 * @param blend Seconds to go from one to the other, 0.25 by default.
 */
declare function SetItemInteractionState(ped: Ped, move: Hash, blend?: number): void;
/**
 * Changes the RGB colour of lights associated with an entity.
 * @param entity Current world entity handle.
 * @param red Red intensity in byte units, 0-255.
 * @param green Green intensity in byte units, 0-255.
 * @param blue Blue intensity in byte units, 0-255.
 */
declare function SetLightsColorForEntity(entity: Entity, red: number, green: number, blue: number): void;
/**
 * Sets the intensity of lights associated with an entity.
 * @param entity Current world entity handle.
 * @param intensity Brightness or contribution multiplier for the selected effect. An upper limit is not confirmed yet.
 */
declare function SetLightsIntensityForEntity(entity: Entity, intensity: number): void;
/**
 * Tells the game that the start is done: it releases the black hold that the game keeps on screen while it loads, so the world shows. The story mode does it itself after placing the player; without it, the resource that spawns the player calls it.
 */
declare function SetLoadingScreenDone(): void;
/**
 * Enables or disables looting flags selected by a 23-bit mask. A value of 3 selects the first two flags.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param lootFlags The flags, added together (bits 0 to 22).
 * @param enabled true enables the named behaviour or flag. false clears it. Seen in the game: false, true.
 */
declare function SetLootingFlag(ped: Ped, lootFlags: number, enabled: boolean): void;
/**
 * Sets the maximum wanted level. Zero suppresses wanted stars.
 * @param wantedLevel Wanted stars from 0 through 6.
 */
declare function SetMaxWantedLevel(wantedLevel: number): void;
/**
 * Sets the real-time duration of one game minute in milliseconds. Zero leaves the duration unchanged.
 * @param milliseconds Real milliseconds per in-game minute. Use a positive duration. Zero is ignored.
 */
declare function SetMillisecondsPerGameMinute(milliseconds: number): void;
/**
 * Marks a position for reveal in the minimap exploration mask.
 * @param position World-space location as x, y and z in metres.
 * @param layerHash Name key selecting a minimap exploration layer.
 */
declare function SetMinimapFowRevealCoordinate(position: Place, layerHash: Hash): void;
/**
 * Toggles updates to the minimap exploration mask for a map layer.
 * @param enabled True enables the named behavior. False disables it. Seen in the game: false, true.
 * @param layerHash Name key selecting a minimap exploration layer. Seen in the game: 0x36548962, 0x00000000.
 */
declare function SetMinimapFowShouldUpdate(enabled: boolean, layerHash: Hash): void;
/**
 * Selects the zone displayed on the minimap.
 * @param zoneHash Name key of the zone to configure or display.
 */
declare function SetMinimapZone(zoneHash: Hash): void;
/**
 * Gives back a model your resource had asked for with RequestModel. The game unloads it when it needs the room.
 * @param model Model name or signed/unsigned 32-bit hash from the appropriate catalogue.
 */
declare function SetModelAsNoLongerNeeded(model: Hash): void;
/**
 * Releases the calling script's claim on a streaming model. Other users can keep it resident.
 * @param modelId Model name, or its hash (GetHashKey).
 */
declare function SetModelAsNoLongerNeeded(modelId: Hash): void;
/**
 * Releases the model request for a key. The model may remain loaded.
 * @param modelKey Key used to request the model by key.
 */
declare function SetModelAsNoLongerNeededByKey(modelKey: number): void;
/**
 * Sets the timer at the top centre ("01:01.000").
 * @param ms The time shown, in milliseconds.
 */
declare function SetModularHudCentralTime(ms: number): void;
/**
 * Shows or hides the timer at the top centre.
 * @param visible true shows it, false hides it.
 */
declare function SetModularHudCentralTimeVisible(visible: boolean): void;
/**
 * Shows or hides the 3-2-1-GO countdown.
 * @param visible true shows it, false hides it.
 */
declare function SetModularHudCountdownVisible(visible: boolean): void;
/**
 * Sets the texture of the game message icon in the modular HUD.
 * @param textureId Full tiled texture ID.
 */
declare function SetModularHudGameMessageIconTexture(textureId: number | string): void;
/**
 * Shows or hides the game message icon in the modular HUD.
 * @param visible True to show, false to hide.
 */
declare function SetModularHudGameMessageIconVisible(visible: boolean): void;
/**
 * Sets the text of the banner at the top centre, a text of the game, translated by it.
 * @param textHash The key of a text of the game (0x912586b9: "New personal best").
 */
declare function SetModularHudGameMessageText(textHash: Hash): void;
/**
 * Sets the look of the banner.
 * @param variant 0: white frame, black text
 */
declare function SetModularHudGameMessageVariant(variant: number): void;
/**
 * Shows or hides the banner at the top centre.
 * @param visible true shows it, false hides it.
 */
declare function SetModularHudGameMessageVisible(visible: boolean): void;
/**
 * Shows or hides the minigolf scoreboard.
 * @param visible True to show, false to hide.
 */
declare function SetModularHudMiniGolfScoreboardVisible(visible: boolean): void;
/**
 * Sets the player's race position (the 2 of "2 / 6").
 * @param position The player's rank, from 1.
 */
declare function SetModularHudPositionCurrent(position: number): void;
/**
 * Sets the total of the race position (the 6 of "2 / 6").
 * @param total The number of racers.
 */
declare function SetModularHudPositionTotal(total: number): void;
/**
 * Shows or hides the race position, on a checkered flag with a pink line.
 * @param visible true shows it, false hides it.
 */
declare function SetModularHudPositionVisible(visible: boolean): void;
/**
 * Sets the large number under the main timer.
 * @param score The number shown.
 */
declare function SetModularHudPrimaryScore(score: number): void;
/**
 * Shows or hides the large number under the main timer.
 * @param visible true shows it, false hides it.
 */
declare function SetModularHudPrimaryScoreVisible(visible: boolean): void;
/**
 * Sets the main timer, at the bottom right. Update it each frame while it runs.
 * @param ms The time shown, in milliseconds.
 */
declare function SetModularHudPrimaryTime(ms: number): void;
/**
 * Shows or hides the main timer, at the bottom right.
 * @param visible true shows it, false hides it.
 */
declare function SetModularHudPrimaryTimeVisible(visible: boolean): void;
/**
 * Sets the pink progress bar at the top centre.
 * @param value From 0 (empty) to 1 (full).
 */
declare function SetModularHudProgress(value: number): void;
/**
 * Shows or hides the progress meter multiplier.
 * @param visible True to show, false to hide.
 */
declare function SetModularHudProgressMultiplierVisible(visible: boolean): void;
/**
 * Shows or hides the pink progress bar at the top centre.
 * @param visible true shows it, false hides it.
 */
declare function SetModularHudProgressVisible(visible: boolean): void;
/**
 * Sets the target score: a small frame with the number and a green dot, under the main score.
 * @param score The number shown.
 */
declare function SetModularHudTargetScore(score: number): void;
/**
 * Shows or hides the target score.
 * @param visible true shows it, false hides it.
 */
declare function SetModularHudTargetScoreVisible(visible: boolean): void;
/**
 * Sets the label of the time to beat, a text of the game, translated by it.
 * @param textHash The key of a text of the game (0xf94a947f: "Time to beat").
 */
declare function SetModularHudTargetText(textHash: Hash): void;
/**
 * Sets the time to beat, in its frame under the main timer.
 * @param ms The time to beat, in milliseconds.
 */
declare function SetModularHudTargetTime(ms: number): void;
/**
 * Shows or hides the time to beat.
 * @param visible true shows it, false hides it.
 */
declare function SetModularHudTargetTimeVisible(visible: boolean): void;
/**
 * Changes the target of an active mounted weapon task. Supply either a ped or a vehicle, never both. Use zero for both to aim at a position.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetPed Other character serving as the target.
 * @param targetVehicle Other vehicle serving as the target.
 * @param aimPosition World position used for aiming.
 */
declare function SetMountedWeaponTarget(ped: Ped, targetPed: Ped, targetVehicle: Vehicle, aimPosition: Place): void;
/**
 * Lowers all the music of the game: race and mission music, radio and score. Sound effects and voices keep their volume, like with the music slider of the game's options.
 * @param volume Decibels under the game's own music volume: 0 is the game's volume, -6 about half as loud, -99 or less silent. Above 0 counts as 0.
 * @param fadeSeconds Time to reach it, from 0 (at once) to 60.
 * @returns true. An error when the volume is not a number or the fade is negative.
 */
declare function SetMusicVolume(volume: number, fadeSeconds?: number): boolean;
/**
 * Puts the waypoint of the player on the map, with its route, as if they had put it themselves.
 * @param x X world coordinate.
 * @param y Y world coordinate.
 * @param z Optional. Z world coordinate
 */
declare function SetNewWaypoint(x: number, y: number, z?: number): void;
/**
 * Sets the remaining nitrous charge as a fraction of the vehicle's nitrous capacity.
 * @param vehicle Live vehicle whose component or surface the operation accesses.
 * @param nitrousFraction Charge as a fraction of rated capacity. 1.0 refills the charge. No clamp was established.
 */
declare function SetNitrousLevel(vehicle: Vehicle, nitrousFraction: number): void;
/**
 * Changes keyboard focus and cursor capture for the resource's UI.
 * @param hasFocus true requests keyboard focus for the UI.
 * @param hasCursor true requests the mouse cursor for the UI.
 */
declare function SetNuiFocus(hasFocus: boolean, hasCursor: boolean): void;
/**
 * Controls whether gameplay continues receiving input while the UI has focus.
 * @param keepInput true keeps gameplay input enabled while the page has focus.
 */
declare function SetNuiFocusKeepInput(keepInput: boolean): void;
/**
 * Controls whether the object may use low-detail buoyancy.
 * @param object Handle of the world object. Fragment operations require a destructible object.
 * @param enabled True enables the behaviour described here. False clears it.
 */
declare function SetObjectAllowLowLodBuoyancy(object: Prop, enabled: boolean): void;
/**
 * Sets the object's breakage scale factor.
 * @param object Handle of the world object. Fragment operations require a destructible object.
 * @param breakScale Multiplier on the object's breakage response. A model-dependent range is possible.
 */
declare function SetObjectBreakScale(object: Prop, breakScale: number): void;
/**
 * Changes the burn state of the object's drawable.
 * @param object Handle of the world object. Fragment operations require a destructible object.
 * @param burnLevel Level to apply. Its scale and accepted range are not confirmed yet.
 * @param burnOption Chooses between applying the level and an alternate burn-state path.
 */
declare function SetObjectBurnLevel(object: Prop, burnLevel: number, burnOption?: boolean): void;
/**
 * Selects an interaction preset for the object.
 * @param object Handle of the world object. Fragment operations require a destructible object.
 * @param presetId Interaction preset selector for this object. The preset list depends on the object. Seen in the game: 0.
 */
declare function SetObjectInteractionPreset(object: Prop, presetId?: number): void;
/**
 * Controls whether the object can be kicked.
 * @param object Handle of the world object. Fragment operations require a destructible object.
 * @param enabled True enables the behaviour described here. False clears it.
 */
declare function SetObjectKickable(object: Prop, enabled: boolean): void;
/**
 * Controls whether building collisions damage the object.
 * @param object Handle of the world object. Fragment operations require a destructible object.
 * @param enabled True enables the behaviour described here. False clears it.
 */
declare function SetObjectTakesDamageFromCollidingWithBuildings(object: Prop, enabled: boolean): void;
/**
 * Controls whether the object can be targeted.
 * @param object Handle of the world object. Fragment operations require a destructible object.
 * @param targetable True allows targeting. False clears that targetable state. Seen in the game: 1.
 */
declare function SetObjectTargettable(object: Prop, targetable: boolean): void;
/**
 * Changes the object's targeting focus settings.
 * @param object Handle of the world object. Fragment operations require a destructible object.
 * @param targetable True allows targeting. False clears that targetable state.
 * @param focusOption Secondary focus switch, cleared when targeting is disabled.
 */
declare function SetObjectTargettableFocus(object: Prop, targetable: boolean, focusOption?: boolean): void;
/**
 * Selects a tint variation supported by this object.
 * @param object Handle of the world object. Fragment operations require a destructible object.
 * @param tintIndex Zero-based index in this model's tint variations. The upper limit depends on the model.
 */
declare function SetObjectTintIndex(object: Prop, tintIndex: number): void;
/**
 * Changes the coordinates of a blip component owned by the current thread. Returns false if rejected.
 * @param blip An existing map blip.
 * @param position World position.
 * @returns Changes the coordinates of a blip component owned by the current thread. Returns false if rejected.
 */
declare function SetOwnedBlipPosition(blip: number, position: Place): boolean;
/**
 * Sets the persistent density cap for parked vehicles.
 * @param maximum Persistent density cap as a fraction. 1.0 restores the normal cap.
 */
declare function SetParkedVehicleDensityLimit(maximum: number): void;
/**
 * Scales parked vehicle density for this frame.
 * @param multiplier Unitless population multiplier. 1 is normal density and 0 requests suppression for this frame.
 */
declare function SetParkedVehicleDensityMultiplierThisFrame(multiplier: number): void;
/**
 * Sets the particle size multiplier for bullet impacts.
 * @param scale Dimensionless size multiplier.
 */
declare function SetParticleFxBulletImpactScale(scale: number): void;
/**
 * Changes the opacity of a looped particle effect.
 * @param effect Handle of a particle effect created by the script.
 * @param alpha Opacity factor, ordinarily 0 transparent to 1 opaque.
 */
declare function SetParticleFxLoopedAlpha(effect: number, alpha: number): void;
/**
 * Changes the colour of an effect that lasts.
 * @param effect Number of the effect, as StartParticleFxLoopedAtCoord returns it.
 * @param redFactor Red, from 0.0 to 1.0.
 * @param greenFactor Green, from 0.0 to 1.0.
 * @param blueFactor Blue, from 0.0 to 1.0.
 */
declare function SetParticleFxLoopedColour(effect: number, redFactor: number, greenFactor: number, blueFactor: number): void;
/**
 * Sets a named evolution parameter on a looped particle effect.
 * @param effect Handle of a particle effect created by the script.
 * @param evolutionHash 32-bit name hash of a property defined by the particle effect.
 * @param value Value assigned to the named evolution channel. Often from 0.0 to 1.0.
 */
declare function SetParticleFxLoopedEvolution(effect: number, evolutionHash: Hash, value: number): void;
/**
 * Sets the far clipping distance for a looped particle effect.
 * @param effect Handle of a particle effect created by the script.
 * @param distance Distance in world metres.
 */
declare function SetParticleFxLoopedFarClipDist(effect: number, distance: number): void;
/**
 * Sets the local offset and rotation of a looped particle effect. Supply all three angles in degrees.
 * @param effect Handle of a particle effect created by the script.
 * @param offset Displacement along x, y and z in metres, measured from the attachment or target position.
 * @param rotation The rotation, in degrees.
 */
declare function SetParticleFxLoopedOffsets(effect: number, offset: Place, rotation: Place): void;
/**
 * Changes the size multiplier of a looped particle effect.
 * @param effect Handle of a particle effect created by the script.
 * @param particleScale Size multiplier clamped to 0-50. Seen in the game: 0.
 */
declare function SetParticleFxLoopedScale(effect: number, particleScale: number): void;
/**
 * Sets the opacity of the next non-looped particle effect. Call it again for each effect.
 * @param alpha Opacity factor, ordinarily 0 transparent to 1 opaque.
 */
declare function SetParticleFxNonLoopedAlpha(alpha: number): void;
/**
 * Sets the colour of the next non-looped particle effect. Call it again for each effect.
 * @param redFactor Red particle colour factor, ordinarily 0-1.
 * @param greenFactor Green particle colour factor, ordinarily 0-1.
 * @param blueFactor Blue particle colour factor, ordinarily 0-1.
 */
declare function SetParticleFxNonLoopedColour(redFactor: number, greenFactor: number, blueFactor: number): void;
/**
 * Substitutes one named particle effect for another.
 * @param assetHash 32-bit identifier of the particle asset.
 * @param replacementHash 32-bit identifier of the replacement particle effect.
 */
declare function SetParticleFxOverride(assetHash: Hash, replacementHash: Hash): void;
/**
 * Keeps the player from opening the pause menu of the game, without a loop, until you give it back or your resource stops.
 * @param disabled true keeps the menu closed, false gives it back.
 */
declare function SetPauseMenuDisabled(disabled: boolean): void;
/**
 * Centers the pause map on a world position at the requested radius.
 * @param center World-space location as x, y and z in metres.
 * @param radius Search or effect radius in metres, measured from the center. Seen in the game: 1500.
 * @param mapOption Switch forwarded to the marker or map operation. Its visual effect is not confirmed yet. Seen in the game: true.
 */
declare function SetPausemapCoordsWithRadius(center: Place, radius: number, mapOption?: boolean): void;
/**
 * Sets the ped's shooting accuracy.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param accuracy Shooting accuracy as an integer from 0 to 100.
 */
declare function SetPedAccuracy(ped: Ped, accuracy: number): void;
/**
 * Configures a wound effect for the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param woundType Selector for the wound effect.
 * @param boneId Skeleton bone identifier. GetPedBoneIndex resolves this identifier for a given skeleton.
 * @param woundVectorA Additional wound vector a parameter. Its interpretation and accepted range are not confirmed yet.
 * @param woundVectorB Additional wound vector b parameter. Its interpretation and accepted range are not confirmed yet.
 * @param intensity Wound-effect strength from 0 to 1 inclusive.
 */
declare function SetPedActivateWoundEffect(ped: Ped, woundType: number, boneId: number, woundVectorA: Place, woundVectorB: Place, intensity: number): void;
/**
 * Sets the ped's active-player classification.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param playerType Active-player type selector.
 */
declare function SetPedActivePlayerType(ped: Ped, playerType: number): void;
/**
 * Sets the ped's reserve for a single ammunition type.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param ammoType Ammunition type name or hash. Obtain it with GetPedAmmoTypeFromWeapon.
 * @param amount Number of reserve rounds to set. Use a nonnegative whole count.
 * @param reasonHash Optional. Why the count changes. The game raises it only with SET_AMOUNT and lowers it only with USED, DROPPED or GIVEN
 */
declare function SetPedAmmoByType(ped: Ped, ammoType: Hash, amount: number, reasonHash?: Hash): void;
/**
 * Makes the ped leader of the specified group.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param group Ped group handle, such as the result of GetPedGroupIndex.
 * @param force false may leave an existing leader in place. true requests replacement, subject to the group's other conditions. Default is false.
 */
declare function SetPedAsGroupLeader(ped: Ped, group: Group, force?: boolean): void;
/**
 * Adds the ped to the specified group.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param group Ped group handle, such as the result of GetPedGroupIndex.
 */
declare function SetPedAsGroupMember(ped: Ped, group: Group): void;
/**
 * Releases the script's claim on the ped and can clear the supplied reference.
 * @param pedRef Storage containing the current 16-byte reference. The operation can clear it.
 */
declare function SetPedAsNoLongerNeeded(pedRef: Ped): void;
/**
 * Writes a Boolean to the ped's blackboard until its expiry.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param key 32-bit blackboard key. Use the same key and value type for subsequent reads or removal.
 * @param value Value to store under the specified key. Seen in the game: false, true.
 * @param lifetimeMs Lifetime in milliseconds. Examples include 1, 60000 and -1. The low 16 bits are stored. -1 is used without a finite expiry. Seen in the game: -1.
 */
declare function SetPedBlackboardBool(ped: Ped, key: Hash, value: boolean, lifetimeMs: number): void;
/**
 * Writes a floating-point value to the ped's blackboard.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param key 32-bit blackboard key. Use the same key and value type for subsequent reads or removal.
 * @param value Value to store under the specified key.
 * @param lifetimeMs Entry lifetime in milliseconds. -1 is used for entries without a finite timer. The stored timer field is 16 bits.
 */
declare function SetPedBlackboardFloat(ped: Ped, key: Hash, value: number, lifetimeMs: number): void;
/**
 * Writes a hash value to a keyed entry on the ped's blackboard.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param key 32-bit blackboard key. Use the same key and value type for subsequent reads or removal.
 * @param valueHash Hash to store as the value, distinct from the entry key.
 * @param lifetimeMs Entry lifetime in milliseconds. -1 is used for entries without a finite timer. The stored timer field is 16 bits.
 */
declare function SetPedBlackboardHash(ped: Ped, key: Hash, valueHash: Hash, lifetimeMs: number): void;
/**
 * Writes a signed integer to the ped's blackboard.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param key 32-bit blackboard key. Use the same key and value type for subsequent reads or removal.
 * @param value Value to store under the specified key.
 * @param lifetimeMs Entry lifetime in milliseconds. -1 is used for entries without a finite timer. The stored timer field is 16 bits. Seen in the game: -1.
 */
declare function SetPedBlackboardInt(ped: Ped, key: Hash, value: number, lifetimeMs: number): void;
/**
 * Selects the ped's brawling style.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param styleHash How it fights with its fists, by its name or its hash: values.md has the 61 of them, for example "BS_BOUNCER" or "BS_GYM_BRO".
 */
declare function SetPedBrawlingStyle(ped: Ped, styleHash: Hash): void;
/**
 * Controls arm inverse kinematics for the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param enabled true enables the named behaviour or flag. false clears it. Seen in the game: true.
 */
declare function SetPedCanArmIk(ped: Ped, enabled: boolean): void;
/**
 * Chooses how easily a ped falls off a motorcycle when it hits something.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param knockOffMode 0: falls as usual. 1: never falls (measured). 2 should make it fall more easily and 3 less easily, not measured. 4: not known.
 */
declare function SetPedCanBeKnockedOffVehicle(ped: Ped, knockOffMode: number): void;
/**
 * Controls whether the ped can be lassoed.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param enabled true enables the named behaviour or flag. false clears it. Seen in the game: false, true.
 */
declare function SetPedCanBeLassoed(ped: Ped, enabled: boolean): void;
/**
 * Controls targeting of the ped while injured.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param enabled true enables the named behaviour or flag. false clears it.
 */
declare function SetPedCanBeTargetedWhenInjured(ped: Ped, enabled: boolean): void;
/**
 * Controls head inverse kinematics for the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param enabled true enables the named behaviour or flag. false clears it. Seen in the game: true.
 */
declare function SetPedCanHeadIk(ped: Ped, enabled: boolean): void;
/**
 * Controls whether the ped can play ambient animations.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param enabled true enables the named behaviour or flag. false clears it. Seen in the game: false, true.
 */
declare function SetPedCanPlayAmbientAnims(ped: Ped, enabled: boolean): void;
/**
 * Controls whether the ped can use ambient base animations.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param enabled true enables the named behaviour or flag. false clears it.
 */
declare function SetPedCanPlayAmbientBaseAnims(ped: Ped, enabled: boolean): void;
/**
 * Controls gesture animations on the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param enabled true enables the named behaviour or flag. false clears it. Seen in the game: false, true.
 * @param gestureSlot Gesture animation slot, 1 through 6 inclusive. The effect associated with each slot is not confirmed yet. Seen in the game: 1, 2.
 */
declare function SetPedCanPlayGestureAnims(ped: Ped, enabled: boolean, gestureSlot: number): void;
/**
 * Controls whether the ped can enter ragdoll physics.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param enabled true enables the named behaviour or flag. false clears it. Seen in the game: false, true.
 */
declare function SetPedCanRagdoll(ped: Ped, enabled: boolean): void;
/**
 * Controls whether a player impact can send the ped into ragdoll.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param enabled true enables the named behaviour or flag. false clears it.
 */
declare function SetPedCanRagdollFromPlayerImpact(ped: Ped, enabled: boolean): void;
/**
 * Sets whether a distant group member may teleport back to its leader.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param group Ped group handle, such as the result of GetPedGroupIndex.
 * @param enabled true lets this group member rejoin its leader by teleporting.
 */
declare function SetPedCanTeleportToGroupLeader(ped: Ped, group: Group, enabled: boolean): void;
/**
 * Controls whether the ped can turn to look during automatic conversations.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param enabled true enables the named behaviour or flag. false clears it. Seen in the game: false, true.
 */
declare function SetPedCanUseAutoConversationLookat(ped: Ped, enabled: boolean): void;
/**
 * Changes the ped's collision capsule.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param capsuleSize Size parameter for the collision capsule. The geometric interpretation is not confirmed yet.
 * @param capsuleOption Additional capsule switch. What each state does is not known yet.
 */
declare function SetPedCapsule(ped: Ped, capsuleSize: number, capsuleOption?: boolean): void;
/**
 * Sets a vertical defensive area around the point for the ped.
 * @param ped Current ped handle.
 * @param position World position.
 * @param radius Positive area radius.
 * @param height Positive full height, centered vertically on the point.
 * @param areaOption Area option applied after creation.
 * @param alternate Selects the alternate area slot.
 * @param updateAnimal Also requests an update for eligible animals.
 */
declare function SetPedCapsuleDefensiveArea(ped: Ped, position: Place, radius: number, height: number, areaOption: boolean, alternate: boolean, updateAnimal: boolean): void;
/**
 * Selects the ped's combat ability level.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param abilityLevel Combat ability category. Seen in the game: 2.
 */
declare function SetPedCombatAbility(ped: Ped, abilityLevel: number): void;
/**
 * Applies a combat attribute identified by hash.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param attributeHash Identifier of a combat attribute definition.
 */
declare function SetPedCombatAttributeHash(ped: Ped, attributeHash: Hash): void;
/**
 * Enables or disables one combat behaviour for the ped.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param attributeIndex What it does in a fight, by its number: numbers.md says what 92 of them do, for example 7 (always fights) or 8 (always runs away).
 * @param enabled true enables the stated behaviour, false disables it.
 */
declare function SetPedCombatAttributes(ped: Ped, attributeIndex: number, enabled: boolean): void;
/**
 * Assigns a combat behaviour to the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param behaviourHash Identifier of a combat behaviour definition.
 */
declare function SetPedCombatBehaviour(ped: Ped, behaviourHash: Hash): void;
/**
 * Resolves the behaviour key and applies it to a ped component in mode 1.
 * @param ped Ped affected by the command.
 * @param behaviourKey Requested behaviour key.
 */
declare function SetPedCombatBehaviourOverride(ped: Ped, behaviourKey: Hash): void;
/**
 * Applies a registered combat profile to the ped. Unknown profiles are ignored.
 * @param ped Character whose state or task is being inspected or changed.
 * @param combatProfile How it fights, by its name or its hash: combat-profiles.md has the list, with their aim and their use of cover, for example "aggressive".
 */
declare function SetPedCombatInfo(ped: Ped, combatProfile: Hash): void;
/**
 * Selects the ped's combat movement mode.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param movementMode Combat movement policy identifier. Seen in the game: 1, 2.
 */
declare function SetPedCombatMovement(ped: Ped, movementMode: number): void;
/**
 * Selects the ped's combat range preference.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param rangeMode Preferred combat range category. Seen in the game: 0, 3.
 */
declare function SetPedCombatRange(ped: Ped, rangeMode: number): void;
/**
 * Applies a combat style with a slot and duration.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param styleHash One of the three of the game, by its number: 0x33938905, 0x51EBA42F or 0x93E7E443. None has a known name.
 * @param styleSlot Selector for the combat style. The slot meanings are not confirmed yet. Seen in the game: 1.
 * @param duration Duration in seconds, converted to milliseconds. Nonpositive values give a zero timer. Seen in the game: -1.
 */
declare function SetPedCombatStyle(ped: Ped, styleHash: Hash, styleSlot?: number, duration?: number): void;
/**
 * Applies a timed modifier to the ped's combat style.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param styleModHash Identifier of a combat-style modifier. Seen in the game: 0x64F125F6, 0x8DF59D30, 0xFC4480F2, 0xCD4C37E0.
 * @param duration Duration in seconds, converted to milliseconds. Nonpositive values give a zero timer. Seen in the game: -1.
 */
declare function SetPedCombatStyleMod(ped: Ped, styleModHash: Hash, duration?: number): void;
/**
 * Sets a ped configuration bit.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param flagIndex The setting, by its number: numbers.md says what 282 of them do, for example 527 (no jumping) or 6 (does not go through the windscreen).
 * @param enabled true enables the named behaviour or flag. false clears it. Seen in the game: false, true.
 */
declare function SetPedConfigFlag(ped: Ped, flagIndex: number, enabled: boolean): void;
/**
 * Shows or hides the current weapon and controls how hiding updates its slots.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @param visible true requests a visible weapon, false requests a hidden weapon.
 * @param forceHidePath When hiding, true forces the slot update path even if a weapon object already exists.
 * @param saveClip When hiding through the slot update path, true attempts to save the clip count to the inventory instance.
 */
declare function SetPedCurrentWeaponVisible(ped: Ped, visible: boolean, forceHidePath: boolean, saveClip: boolean): void;
/**
 * Sets the cleanliness rating associated with damage on the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param cleanliness Damage cleanliness classification from 0 to 3 inclusive. The class labels are not known yet.
 */
declare function SetPedDamageCleanliness(ped: Ped, cleanliness: number): void;
/**
 * Sets a ped's defense multiplier for a damage category.
 * @param ped Current ped handle.
 * @param defenseType Defense type from 0 through 18.
 * @param multiplier Multiplier to apply. Use 1 for neutral.
 */
declare function SetPedDefenseTypeModifier(ped: Ped, defenseType: number, multiplier: number): void;
/**
 * Sets a direction for the ped's defensive area.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param direction Direction of the defensive area in three dimensions.
 * @param areaOption Additional area switch. What each state does is not known yet.
 */
declare function SetPedDefensiveAreaDirection(ped: Ped, direction: Place, areaOption?: boolean): void;
/**
 * Assigns a defensive volume to the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param volumeId Handle of an existing spatial volume.
 * @param areaOptionA Additional area a switch. What each state does is not known yet.
 * @param areaOptionB Additional area b switch. What each state does is not known yet.
 * @param areaOptionC Additional area c switch. What each state does is not known yet.
 */
declare function SetPedDefensiveAreaVolume(ped: Ped, volumeId: number, areaOptionA?: boolean, areaOptionB?: boolean, areaOptionC?: boolean): void;
/**
 * Attaches the ped's spherical defensive area to an entity.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param entity World entity used as the target or attachment reference.
 * @param offset Translation in the local frame, in metres.
 * @param radius Radius measured from the supplied centre, in metres.
 * @param areaOptionA Additional area a switch. What each state does is not known yet.
 * @param areaOptionB Additional area b switch. What each state does is not known yet.
 */
declare function SetPedDefensiveSphereAttachedToEntity(ped: Ped, entity: Entity, offset: Place, radius: number, areaOptionA?: boolean, areaOptionB?: boolean): void;
/**
 * Scales pedestrian population and scenario quotas for the current frame.
 * @param multiplier Unitless population multiplier. 1 is normal density and 0 requests suppression for this frame.
 */
declare function SetPedDensityMultiplierThisFrame(multiplier: number): void;
/**
 * Sets the direction the ped should face.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param heading Desired world heading in degrees, wrapped over one full turn (360).
 */
declare function SetPedDesiredHeading(ped: Ped, heading: number): void;
/**
 * Gives a ped another way of walking and running. It stays until ClearPedDesiredLocoMotionType.
 * @param ped Handle of the target ped.
 * @param motionHash Way of moving, by its name or its hash: walk-styles.md has the 109 of them, for example "casual", "generic_med_drunk" (drunk), "injured_left_leg" (limping), "arrested", "pushing_vehicle", "stealth" or "heavy". One the model does not have never loads.
 */
declare function SetPedDesiredLocoMotionType(ped: Ped, motionHash: Hash): void;
/**
 * Changes the ped's desired movement blend ratio.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param moveBlendRatio Unitless locomotion blend value used to choose or request a gait. Seen in the game: 3, 1.0.
 */
declare function SetPedDesiredMoveBlendRatio(ped: Ped, moveBlendRatio: number): void;
/**
 * Changes the ped's preference for belonging to a group.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param enabled true enables the named behaviour or flag. false clears it. Seen in the game: true.
 */
declare function SetPedDesiresGroup(ped: Ped, enabled: boolean): void;
/**
 * Makes a ped drop a weapon by its name: it stays on the ground, to be picked up.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @param weaponHash Weapon definition name or hash, for example weaponspec_autorifle_special_default.
 */
declare function SetPedDropsInventoryWeapon(ped: Ped, weaponHash: Hash): void;
/**
 * Adds or clears the chosen bits in the character's weapon-drop policy on death.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @param dropMask Bit mask controlling drops on death. Only the low eight bits are stored. Use 0-255. The meaning of individual bits is not confirmed yet.
 * @param enabled true enables this policy for the character. false disables it.
 */
declare function SetPedDropsWeaponsWhenDead(ped: Ped, dropMask: number, enabled: boolean): void;
/**
 * Sets the ped's drunken movement state and level.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param enabled true enables the named behaviour or flag. false clears it. Seen in the game: true.
 * @param drunkness Strength of the drunken movement effect. Scale limits are not confirmed yet. Seen in the game: 1.
 */
declare function SetPedDrunkness(ped: Ped, enabled: boolean | null, drunkness: number): void;
/**
 * Sets the ped's fall-damage scale. Values outside the inclusive range -1 to 50 are ignored.
 * @param ped Character whose state or task is being inspected or changed.
 * @param damageScale Unitless damage multiplier. Accepted range -1 to 50 inclusive. The meaning of -1 is not confirmed yet. Examples: -1, 15.
 */
declare function SetPedFallDamageScale(ped: Ped, damageScale: number): void;
/**
 * Assigns a firing pattern to the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param patternHash How it shoots, by its name or its hash: values.md has the 76 of them, for example "FIRING_PATTERN_FULL_AUTO_LONGARM" or "FIRING_PATTERN_SINGLE_SHOT".
 */
declare function SetPedFiringPattern(ped: Ped, patternHash: Hash): void;
/**
 * Sets or clears selected flee attributes on the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param fleeMask Flee attributes to change. Only bits 0-10 are used, so the effective mask is 0-2047. Seen in the game: 1, 2, 4, 8, 160, 506.
 * @param enabled true enables the named behaviour or flag. false clears it. Seen in the game: false, true.
 */
declare function SetPedFleeAttributes(ped: Ped, fleeMask: number, enabled: boolean): void;
/**
 * Controls gravity for the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param enabled true enables the named behaviour or flag. false clears it.
 */
declare function SetPedGravity(ped: Ped, enabled: boolean): void;
/**
 * Stores a passenger seat preference in five bits. Use a valid seat index for the vehicle. An oversized value can select a different seat.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param seatIndex Passenger-seat index to associate with the member. Its slot mapping is not confirmed yet.
 */
declare function SetPedGroupMemberPassengerIndex(ped: Ped, seatIndex: number): void;
/**
 * Sets the ped's headshot damage multiplier.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param multiplier Scaling factor for the quantity named by this function. 1 represents unit scale.
 */
declare function SetPedHeadshotDamageMultiplier(ped: Ped, multiplier: number): void;
/**
 * Sets how much a ped can take, and fills its health up at once.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param healthConfigHash How much it can take, by its name or its hash: values.md has the 63 of them, for example "HEALTH_GANG_COMPANION" (1,250 points) or "HEALTH_SP_PLAYER" (100).
 */
declare function SetPedHealthConfig(ped: Ped, healthConfigHash: Hash): void;
/**
 * Changes the ped's incapacitation flags.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param flags Bit mask for this operation. The accepted combinations are only partially known.
 * @param enabled true enables the named behaviour or flag. false clears it.
 */
declare function SetPedIncapacitationFlags(ped: Ped, flags: number, enabled: boolean): void;
/**
 * Toggles unlimited ammunition for one weapon carried by the ped.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param enabled true enables the stated behaviour, false disables it.
 * @param weaponHash Weapon definition name or 32-bit hash from the weapons catalogue.
 */
declare function SetPedInfiniteAmmo(ped: Ped, enabled: boolean, weaponHash: Hash): void;
/**
 * Toggles unlimited ammunition across the ped's weapons.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param enabled true enables the stated behaviour, false disables it.
 */
declare function SetPedInfiniteAmmoAllWeapons(ped: Ped, enabled: boolean): void;
/**
 * Toggles firing without depleting the magazine.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param enabled true enables the stated behaviour, false disables it.
 */
declare function SetPedInfiniteAmmoClip(ped: Ped, enabled: boolean): void;
/**
 * Assigns an interaction personality to the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param personalityHash Identifier of the personality definition.
 */
declare function SetPedInteractionPersonality(ped: Ped, personalityHash: Hash): void;
/**
 * Places a ped into a vehicle seat at once, without the getting-in animation.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param vehicle Vehicle being tested or entered. Use a current vehicle handle.
 * @param seatIndex -1 selects the driver. Passenger slots start at 0. -2 also occurs, but its selection rule is not known yet. Seen in the game: 0, 1, 2, 3, -1, -2.
 */
declare function SetPedIntoVehicle(ped: Ped, vehicle: Vehicle, seatIndex: number): void;
/**
 * Controls whether automatic doors ignore the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param enabled true enables the named behaviour or flag. false clears it.
 */
declare function SetPedIsIgnoredByAutoOpenDoors(ped: Ped, enabled: boolean): void;
/**
 * Controls whether the ped keeps the assigned task after its script ends.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param enabled true enables the stated behaviour, false disables it.
 */
declare function SetPedKeepTask(ped: Ped, enabled: boolean): void;
/**
 * Changes a lasso restraint flag on the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param flagIndex Index of a lasso restraint bit, from 0 to 31.
 * @param enabled true enables the named behaviour or flag. false clears it.
 */
declare function SetPedLassoHogtieFlag(ped: Ped, flagIndex: number, enabled: boolean): void;
/**
 * Updates a ped's law behaviour and requests a refresh of the associated state.
 * @param ped Character whose state or task is being inspected or changed.
 * @param behaviourKey Law behaviour selector for this ped. Values and labels are not confirmed yet.
 */
declare function SetPedLawBehaviour(ped: Ped, behaviourKey: number): void;
/**
 * Selects a leg inverse-kinematics mode.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param ikMode Leg IK mode, 0 through 3 inclusive. Individual mode names are not known yet.
 */
declare function SetPedLegIkMode(ped: Ped, ikMode: number): void;
/**
 * Sets the ped's maximum health.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param healthPoints Maximum health in whole health points.
 */
declare function SetPedMaxHealth(ped: Ped, healthPoints: number): void;
/**
 * Sets the fastest pace a ped may take, whatever its tasks ask. It stays until ResetPedMaxMoveBlendRatio.
 * @param ped Handle of the target ped.
 * @param ratio Fastest pace allowed, from 0.0 to 3.0 (no limit). Measured on a man of the street: 0.5 gives 1.1 metres per second, 1.0 1.8 (a walk), 1.5 2.3, 2.0 5.7 (a run), 2.5 6.4 and 3.0 7.1. A ped that already runs takes about two seconds to slow down.
 */
declare function SetPedMaxMoveBlendRatio(ped: Ped, ratio: number): void;
/**
 * Sets the base time in water in seconds. A negative value restores the ped's default. A higher-priority limit can override it.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param timeLimitSeconds The limit, in seconds.
 */
declare function SetPedMaxTimeInWater(ped: Ped, timeLimitSeconds: number): void;
/**
 * Sets the maximum time the ped can spend underwater.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param timeLimit Time limit. Its unit and upper bound are not confirmed yet.
 */
declare function SetPedMaxTimeUnderwater(ped: Ped, timeLimit: number): void;
/**
 * Requests a known action during an active melee fight. True means the request was sent, without guaranteeing execution.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param actionHash Likely a 32-bit key for the melee action.
 * @returns Whether the requested change was accepted.
 */
declare function SetPedMeleeAction(ped: Ped, actionHash: Hash): boolean;
/**
 * Sets a minimum movement blend ratio for the ped.
 * @param ped Current ped handle.
 * @param ratio Ped movement blend ratio.
 */
declare function SetPedMinMoveBlendRatio(ped: Ped, ratio: number): void;
/**
 * Sets the ped's carried money field.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param amount Carried money, 0-65535. A negative value is ignored. Larger values retain only the low 16 bits.
 */
declare function SetPedMoney(ped: Ped, amount: number): void;
/**
 * Requests an arrival heading during the ped's current movement.
 * @param ped Current ped handle.
 * @param arrivalHeading Arrival heading in degrees, preferably between -180 and 180. The value 40000 keeps the unrestricted case.
 */
declare function SetPedMoveArrivalHeading(ped: Ped, arrivalHeading: number): void;
/**
 * Asks the moving ped to face an entity.
 * @param ped Current ped handle.
 * @param target Live target entity.
 */
declare function SetPedMoveFacingEntity(ped: Ped, target: Entity): void;
/**
 * Overrides the movement rate from 0 to 1.15 inclusive. Values outside this range are ignored.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param moveRate Requested movement rate.
 */
declare function SetPedMoveRateOverride(ped: Ped, moveRate: number): void;
/**
 * Removes the ped from its transport seat with the supplied detachment option.
 * @param ped Character whose state or task is being inspected or changed.
 * @param detachMode Seat removal option passed to the movement system. The domain is not confirmed yet.
 */
declare function SetPedOffTransportSeat(ped: Ped, detachMode: number): void;
/**
 * Puts an outfit on a ped. A ped made by CreatePed stays invisible until it wears one: call SetPedOutfit(ped) right after.
 * @param ped The ped to dress.
 * @param outfit Optional: the name of an outfit of this ped's model, e.g. "outfit_02", or the code GetEquippedOutfitForPed returns. Without it, the outfit the ped already has is put on for real.
 */
declare function SetPedOutfit(ped: Ped, outfit?: Hash): void;
/**
 * Assigns a personality definition to the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param personalityHash The personality, by its name or its hash: values.md has the 297 of them, for example "standard_ped", "military" or "gym_bro".
 */
declare function SetPedPersonality(ped: Ped, personalityHash: Hash): void;
/**
 * Limits the population budget scale used in automatic mode. A context-dependent minimum may still raise it.
 * @param budgetScale Scale from 0 through 1. Out-of-range values are ignored.
 */
declare function SetPedPopulationBudgetScaleLimit(budgetScale: number): void;
/**
 * Overrides the character population budget scale. Values from zero up to but excluding one replace the normal calculation. One restores it.
 * @param budgetScale Scale from 0 through 1. Out-of-range values are ignored.
 */
declare function SetPedPopulationBudgetScaleOverride(budgetScale: number): void;
/**
 * Sets the ragdoll scale associated with a bone.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param boneId Skeleton bone identifier. GetPedBoneIndex resolves this identifier for a given skeleton.
 * @param scale Scale on the x, y and z axes for the selected bone.
 */
declare function SetPedRagdollBoneScale(ped: Ped, boneId: number, scale: Place): void;
/**
 * Sets the ped's default relationship group.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param groupHash Identifier of a relationship group.
 */
declare function SetPedRelationshipGroupDefaultHash(ped: Ped, groupHash: Hash): void;
/**
 * Assigns a relationship group to the ped.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param groupHash Relationship group name or hash, e.g. "rel_player_ally".
 */
declare function SetPedRelationshipGroupHash(ped: Ped, groupHash: Hash): void;
/**
 * Sets the ped's firing rate.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param shootRate Positive rate setting. The game multiplies it by 0.01 and caps the converted value at 10. An input of 100 corresponds to a factor of 1.
 */
declare function SetPedShootRate(ped: Ped, shootRate: number): void;
/**
 * Requests a temporary change in firing rate.
 * @param ped Current ped handle.
 * @param rate Strictly positive rate multiplied by 0.01.
 * @param interval Delay added to the current counter. Unit unknown.
 */
declare function SetPedShootRateForDuration(ped: Ped, rate: number, interval: number): void;
/**
 * Sets how the ped responds to avoidance volumes. Out-of-range modes are ignored.
 * @param ped Character whose state or task is being inspected or changed.
 * @param avoidanceMode Mode 0, 1 or 2. The effect of each mode is not confirmed yet.
 */
declare function SetPedShouldIgnoreAvoidanceVolumes(ped: Ped, avoidanceMode: number): void;
/**
 * Assigns a spherical defensive area to the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param position World coordinates of the point, in metres.
 * @param radius Radius measured from the supplied centre, in metres.
 * @param areaOptionA Additional area a switch. What each state does is not known yet.
 * @param areaOptionB Additional area b switch. What each state does is not known yet.
 * @param areaOptionC Additional area c switch. What each state does is not known yet.
 */
declare function SetPedSphereDefensiveArea(ped: Ped, position: Place, radius: number, areaOptionA?: boolean, areaOptionB?: boolean, areaOptionC?: boolean): void;
/**
 * Overrides visible sweat on the ped. A negative value clears the override.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param sweat Sweat override level. Negative releases the override. The maximum visible level is not confirmed yet. Seen in the game: -1.
 */
declare function SetPedSweat(ped: Ped, sweat: number): void;
/**
 * Selects how the ped responds to losing its target.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param responseType Response category to use after losing a target. Seen in the game: 0.
 */
declare function SetPedTargetLossResponse(ped: Ped, responseType: number): void;
/**
 * Sets weapon damage scaling from the ped to the player.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param multiplier Scaling factor for the quantity named by this function. 1 represents unit scale.
 */
declare function SetPedToPlayerWeaponDamageModifier(ped: Ped, multiplier: number): void;
/**
 * Makes a ped fall.
 * @param ped The ped.
 * @param request Optional: how it falls, and for how long. Its fields are below. Bytes made with string.pack still work.
 * @returns true when the request was taken; the fall itself shows in IsPedRagdoll.
 */
declare function SetPedToRagdollWithRequest(ped: Ped, request?: { /** The kind of fall; without it, the ordinary one. */ kind?: Hash; /** The shortest time on the ground, in milliseconds. */ min?: number; /** The longest. */ max?: number; }): boolean;
/**
 * Sets a ped's transport and seat preference in one of three preference slots.
 * @param ped Character whose state or task is being inspected or changed.
 * @param transport Live transport entity whose seats or configuration are being used.
 * @param preferenceSlot Preference storage slot. Only 0, 1 and 2 are accepted. Examples: 0.
 * @param preferenceFlags Seat preference bit mask. Bit 2 interacts with bits 3 and 4 when a transport is missing. Individual behaviours are not confirmed yet.
 * @param preferredSeat Requested seat selector. -2, -1 and 0 occur. The code adds one before storing it. Examples: 0xFFFFFFFE, 0xFFFFFFFF, 0.
 */
declare function SetPedUseTransportSeatPreference(ped: Ped, transport: Entity, preferenceSlot: number, preferenceFlags: number, preferredSeat: number): void;
/**
 * Turns action mode on or off. The last argument is a duration in milliseconds. Use -1 for no time limit.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param enabled true enables the named behaviour or flag. false clears it.
 * @param durationMs Duration in milliseconds
 */
declare function SetPedUsingActionMode(ped: Ped, enabled: boolean, durationMs: number): void;
/**
 * Sets the ped's voice volume.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param volume Voice volume level. The unit and maximum are not confirmed yet. Seen in the game: 10, 1.
 */
declare function SetPedVoiceVolume(ped: Ped, volume: number): void;
/**
 * Changes weapon visibility at one attachment point.
 * @param ped Character whose equipment or state is being inspected or changed.
 * @param attachPoint Attachment index, 0 through 17. An empty slot has no weapon. Slot 0 is the primary slot.
 * @param visible true requests a visible weapon, false requests a hidden weapon.
 */
declare function SetPedWeaponAttachPointVisibility(ped: Ped, attachPoint: number, visible: boolean): void;
/**
 * Sets the amount of visible wetness on the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param wetness Strength of the wetness effect. Seen in the game: 0.
 */
declare function SetPedWetnessAmount(ped: Ped, wetness: number): void;
/**
 * Sets the height reached by wetness on the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param height Height of the wetness boundary. The origin of this measurement is not confirmed yet. Seen in the game: 1.
 */
declare function SetPedWetnessHeight(ped: Ped, height: number): void;
/**
 * Sets an alternate position for the persistent character.
 * @param perschar Live persistent character handle.
 * @param position World position.
 */
declare function SetPerscharAlternatePosition(perschar: Entity, position: Place): void;
/**
 * Changes whether a persistent character may be killed.
 * @param perscharHash Lookup key of the persistent character definition.
 * @param enabled True enables the named setting and false clears it.
 */
declare function SetPerscharCanBeKilled(perscharHash: Hash, enabled: boolean): void;
/**
 * Changes the outfit saved in a persistent-character record.
 * @param characterHash Persistent story identity name or hash, such as "jason" or "lucia".
 * @param outfitHash Outfit name or hash supported by the character's model.
 */
declare function SetPerscharOutfit(characterHash: Hash, outfitHash: Hash): void;
/**
 * Passes a position to the persistent character's component in mode zero.
 * @param character Reference to the persistent character.
 * @param position Position of the point used by the operation.
 */
declare function SetPerscharPosition(character: Entity, position: Place): void;
/**
 * Stores the value used to choose a bit for a persistent character request. The purpose of the mask is not confirmed yet.
 * @param characterKey Key used to look up the persistent character. 32-bit identifier for the lookup.
 * @param entryKey Lookup key of the entry. Unsigned integer input. Which values are valid is not known yet.
 * @param bitIndex Likely index, only the low five bits are used to form the mask.
 */
declare function SetPerscharRequestBitIndex(characterKey: Hash, entryKey: number, bitIndex: number): void;
/**
 * Updates the code used to group a persistent character's requests. Both keys must identify an existing entry.
 * @param characterKey Key used to look up the persistent character. 32-bit identifier for the lookup.
 * @param entryKey Lookup key of the entry. Unsigned integer input. Which values are valid is not known yet.
 * @param groupCode Likely request grouping code.
 */
declare function SetPerscharRequestGroupCode(characterKey: Hash, entryKey: number, groupCode: number): void;
/**
 * Assigns a schedule to a persistent-character definition.
 * @param characterHash Identity of a persistent-character definition. GetPerscharInfoHash reads it from a record.
 * @param scheduleHash Identifier of the schedule to assign. Seen in the game: 0x00000000.
 */
declare function SetPerscharSchedule(characterHash: Hash, scheduleHash: Hash): void;
/**
 * Sets the fuel quantity as a fraction of tank capacity. Values outside 0-1 are ignored.
 * @param vehicle Live vehicle whose component or surface the operation accesses.
 * @param fuelFraction Unitless fraction, 0.0 empty to 1.0 full. Examples: 1.0, 0.1, 0, 0.75.
 */
declare function SetPetrolLevelFraction(vehicle: Vehicle, fuelFraction: number): void;
/**
 * Marks the pickup as unavailable or available for looting.
 * @param pickup Pickup record returned by creation. Its visible object can be retrieved separately.
 * @param blocked True suppresses the behaviour. False lifts the restriction.
 */
declare function SetPickupNotLootable(pickup: Entity, blocked: boolean): void;
/**
 * Controls whether the player can pick up a hat.
 * @param player Local player index returned by GetPlayerIndex().
 * @param enabled true enables the named behaviour or flag. false clears it.
 */
declare function SetPlayerCanPickupHat(player: number, enabled: boolean): void;
/**
 * Stores a value associated with player character selection. Its meaning is uncertain.
 * @param value 32-bit selection value. Zero has been observed.
 */
declare function SetPlayerCharacterSelectionValue(value: number): void;
/**
 * Sets the player's defense modifier for a damage category.
 * @param player Local player index returned by GetPlayerIndex().
 * @param defenseType Identifier of the defense category to modify. Seen in the game: 10.
 * @param multiplier Scaling factor for the quantity named by this function. 1 represents unit scale. Seen in the game: 0, 1.
 */
declare function SetPlayerDefenseTypeModifier(player: number, defenseType: number | null, multiplier: number): void;
/**
 * Passes a vehicle target to a player flight task or stores it for later. Returns whether the request was accepted.
 * @param player Local player index. Use 0. Only the low byte is read.
 * @param flightVehicle Valid target vehicle.
 * @param targetOffset Vector associated with the target. Zero becomes (0, 0, 10).
 * @param amount Value from 0 to 1.
 * @param flightValue Values very close to zero become zero. Otherwise the minimum is 15. Unit unknown.
 * @returns Passes a vehicle target to a player flight task or stores it for later. Returns whether the request was accepted.
 */
declare function SetPlayerFlightTaskVehicleTarget(player: number, flightVehicle: Vehicle, targetOffset: Place, amount: number, flightValue: number): boolean;
/**
 * Controls forced player aim at an entity.
 * @param player Local player index returned by GetPlayerIndex().
 * @param enabled true enables the named behaviour or flag. false clears it.
 * @param entity World entity used as the target or attachment reference.
 * @param aimMode Forced-aim mode selector.
 * @param aimOptionA Additional aim a switch. What each state does is not known yet.
 * @param aimOptionB Additional aim b switch. What each state does is not known yet.
 */
declare function SetPlayerForcedAim(player: number, enabled: boolean, entity: Entity, aimMode: number, aimOptionA?: boolean, aimOptionB?: boolean): void;
/**
 * Forces the local player to aim at a fixed world position.
 * @param player Local player index. Use 0. Only the low byte is read.
 * @param aimPoint World point to aim at.
 * @param aimOptionA First aiming option. Its effect needs testing.
 * @param aimOptionB Second aiming option. Its effect needs testing.
 */
declare function SetPlayerForcedAimAtPosition(player: number, aimPoint: Place, aimOptionA?: boolean, aimOptionB?: boolean): void;
/**
 * Disables the player's greeting interaction with the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param player Local player index returned by GetPlayerIndex().
 * @param durationMs Duration in milliseconds. Seen in the game: 0.
 */
declare function SetPlayerGreetDisabledForPed(ped: Ped, player: number, durationMs: number): void;
/**
 * Records discovery of a character name and optionally triggers a notification.
 * @param player Local player index returned by GetPlayerIndex().
 * @param discoveryType Category of the name-discovery record. Seen in the game: 0, 3.
 * @param discoveryHash Identifier of the discoverable character name.
 * @param notifyOnDiscovery Request a notification the first time this name is recorded. Seen in the game: false.
 * @param forceNotify Request a notification even when the name is already recorded. Seen in the game: false.
 */
declare function SetPlayerHasDiscoveredCharacterNameSp(player: number, discoveryType: number, discoveryHash: Hash, notifyOnDiscovery?: boolean, forceNotify?: boolean): void;
/**
 * Sets the player's health recovery multiplier.
 * @param player Local player index returned by GetPlayerIndex().
 * @param multiplier Scaling factor for the quantity named by this function. 1 represents unit scale.
 */
declare function SetPlayerHealthRechargeMultiplier(player: number, multiplier: number): void;
/**
 * Adjusts the local player's minimum accuracy modifier.
 * @param player Local player index returned by GetPlayerIndex().
 * @param multiplier Scaling factor for the quantity named by this function. 1 represents unit scale.
 */
declare function SetPlayerLocalAccuracyFloorModifier(player: number, multiplier: number): void;
/**
 * Sets the local player's upper movement blend limit and recalculates movement.
 * @param player Local player index. Use 0. Only the low byte is read.
 * @param moveBlendRatio Requested movement blend ratio.
 */
declare function SetPlayerMaxMoveBlendRatio(player: number, moveBlendRatio: number): void;
/**
 * Turns the player into a new ped of this model, at the same place or in the same seat.
 * @param player Accepted for compatibility. The local player is always used.
 * @param model Model name, or its hash (GetHashKey). A ped.
 * @returns true on success, false on failure (the reason in the F8 console).
 */
declare function SetPlayerModel(player: number, model: Hash): Promise<boolean>;
/**
 * Changes a law enforcement flag for the player ped. Its effect on investigations is unknown.
 * @param playerPed Current player character, normally PlayerPedId().
 * @param enabled True sets the flag, false clears it.
 */
declare function SetPlayerPedLawFlag23(playerPed: Ped, enabled: boolean): void;
/**
 * Controls simulated aiming input for the player.
 * @param player Local player index returned by GetPlayerIndex().
 * @param enabled true enables the named behaviour or flag. false clears it.
 */
declare function SetPlayerSimulateAiming(player: number, enabled: boolean): void;
/**
 * Selects a player targeting mode.
 * @param targetMode Targeting mode identifier.
 * @param targetOption Additional target switch. What each state does is not known yet.
 */
declare function SetPlayerTargetingMode(targetMode: number, targetOption?: boolean): void;
/**
 * Sets how loud this player hears another one.
 * @param player Another player, by index or by ID on the server.
 * @param volume 1.0 as it is, 0.0 not to hear them any more, 2.0 at most.
 * @returns done (boolean) - false without voice chat, or for yourself.
 */
declare function SetPlayerVoiceVolume(player: number, volume: number): boolean;
/**
 * Finds the ground below a position and gives the position 1.5 m above it: where to put a ped or a vehicle.
 * @param groundCoords A position above the ground.
 * @returns result (boolean) - True when the ground was found. ; groundCoords (vector3) - The same position, 1.5 m above the ground; unchanged when it was not found.
 */
declare function SetPositionAboveGround(groundCoords: Place): [boolean, Vector3];
/**
 * Lets a role of a conversation speak from a place, with no character.
 * @param conversation The conversation, by its name or its hash.
 * @param role Who speaks: a role of the conversation.
 * @param position Where the voice comes from.
 */
declare function SetPositionForNullConvPed(conversation: Hash, role: Hash, position: Place): void;
/**
 * Requests an absolute playback position on the station. A target outside its duration is rejected. The unit is unknown.
 * @param stationKey Hash of an existing radio station.
 * @param targetTime Finite position from zero inclusive to the duration exclusive. Unit unknown.
 * @returns Requests an absolute playback position on the station. A target outside its duration is rejected. The unit is unknown.
 */
declare function SetRadioStationPlaybackTime(stationKey: Hash, targetTime: number): boolean;
/**
 * Sets selected ragdoll blocking bits.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param flags What no longer makes it fall: add the numbers of numbers.md together, for example 1 (a bullet).
 */
declare function SetRagdollBlockingFlags(ped: Ped, flags: number): void;
/**
 * Sets the rain intensity override.
 * @param intensity Floating-point strength of the specified effect. Clamping and absolute units are not confirmed yet. Seen in the game: 0.
 */
declare function SetRain(intensity: number): void;
/**
 * Enables or disables ambient boat traffic.
 * @param enabled true lets the boats of the traffic sail, false does not.
 */
declare function SetRandomBoats(enabled: boolean): void;
/**
 * Enables or disables ambient train traffic.
 * @param enabled true lets the trains run, without bringing one at once
 */
declare function SetRandomTrains(enabled: boolean): void;
/**
 * Scales ordinary traffic for the current frame.
 * @param multiplier Unitless population multiplier. 1 is normal density and 0 requests suppression for this frame.
 */
declare function SetRandomVehicleDensityMultiplierThisFrame(multiplier: number): void;
/**
 * Selects a random weather type and optionally applies the weather eligibility filter.
 * @param filterWeather True scans for an eligible weather entry. False accepts the initial random selection.
 */
declare function SetRandomWeatherType(filterWeather: boolean): void;
/**
 * Sets one group's relationship toward another. Call again with the groups reversed for reciprocity.
 * @param relationship What the first group feels for the second, by its number: numbers.md has the 6 of them. 5 is hatred.
 * @param sourceGroup Relationship group whose attitude changes.
 * @param targetGroup Relationship group toward which the attitude applies.
 */
declare function SetRelationshipBetweenGroups(relationship: number, sourceGroup: Hash, targetGroup: Hash): void;
/**
 * Sets the protagonists' relationship score within its active floor and ceiling, up to 100 points. The score can be locked by story state.
 * @param bondPoints Requested relationship points. The active bounds normally start at 0 and 100.
 * @param reasonHash Reason attached to the change. Zero selects the default reason, 0xC401B1A5.
 */
declare function SetRelationshipLevel(bondPoints: number, reasonHash: Hash): void;
/**
 * Sets the floor used by subsequent relationship-score changes.
 * @param minimumPoints Relationship-score threshold in points, normally 0-100. Keep the floor at or below the ceiling.
 */
declare function SetRelationshipLowerBound(minimumPoints: number): void;
/**
 * Selects the protagonists' relationship state and clears pending score changes when the state changes.
 * @param bondState Relationship stage, 0 running on empty, 1 not so hot, 2 crazy in love, 3 hot together. Story progress can change the displayed label. Examples: 0, 1, 3.
 */
declare function SetRelationshipState(bondState: number): void;
/**
 * Sets the ceiling used by subsequent relationship-score changes.
 * @param maximumPoints Relationship-score threshold in points, normally 0-100. Keep the floor at or below the ceiling.
 */
declare function SetRelationshipUpperBound(maximumPoints: number): void;
/**
 * Stores a persistent string for this resource and side.
 * @param key Key name within the current store or metadata collection.
 * @param value Value in the type indicated by the signature.
 */
declare function SetResourceKvp(key: string, value: string): void;
/**
 * Stores a persistent floating-point value for this resource and side.
 * @param key Key name within the current store or metadata collection.
 * @param value Value in the type indicated by the signature.
 */
declare function SetResourceKvpFloat(key: string, value: number): void;
/**
 * Stores a persistent floating-point value for this resource and side. Alias of SetResourceKvpFloat.
 * @param key Key name within the current store or metadata collection.
 * @param value Value in the type indicated by the signature.
 */
declare function SetResourceKvpFloatNoSync(key: string, value: number): void;
/**
 * Stores a persistent integer. A numeric value is rounded down before storage.
 * @param key Key name within the current store or metadata collection.
 * @param value Value in the type indicated by the signature.
 */
declare function SetResourceKvpInt(key: string, value: number): void;
/**
 * Stores a persistent integer. A numeric value is rounded down before storage. Alias of SetResourceKvpInt.
 * @param key Key name within the current store or metadata collection.
 * @param value Value in the type indicated by the signature.
 */
declare function SetResourceKvpIntNoSync(key: string, value: number): void;
/**
 * Stores a persistent string for this resource and side. Alias of SetResourceKvp.
 * @param key Key name within the current store or metadata collection.
 * @param value Value in the type indicated by the signature.
 */
declare function SetResourceKvpNoSync(key: string, value: string): void;
/**
 * Enables or disables a scenario group by name or hash: the people and vehicles that give life to a place (a club, a vehicle park, stands). To see them at once, follow it with InstantlyFillPedPopulation.
 * @param groupHash Name or hash of the desired group.
 * @param enabled true enables the stated behaviour, false disables it.
 */
declare function SetScenarioGroupEnabledHash(groupHash: Hash, enabled: boolean): void;
/**
 * Sets a secondary pedestrian density multiplier for the current frame.
 * @param multiplier Unitless secondary pedestrian multiplier. The population subset affected is unknown.
 */
declare function SetScenarioPedDensityMultiplierThisFrame(multiplier: number): void;
/**
 * Enables or disables one scenario point.
 * @param scenarioPoint 64-bit identifier of an existing scenario point.
 * @param enabled true enables the stated behaviour, false disables it.
 */
declare function SetScenarioPointActive(scenarioPoint: number | string, enabled: boolean): void;
/**
 * Changes one numbered flag on a scenario point.
 * @param scenarioPoint Scenario point handle from a scenario search. Only the first 64-bit word is read.
 * @param flagIndex Index of the individual behaviour flag to read or change. Seen in the game: 24, 8, 78, 92.
 * @param enabled Enables the behaviour described here. Accepts true or false.
 */
declare function SetScenarioPointFlag(scenarioPoint: Entity, flagIndex: number, enabled: boolean): void;
/**
 * Sets flag 24 on the scenario point.
 * @param scenarioPoint 64-bit identifier of an existing scenario point.
 * @param value true sets flag 24, false clears it. Its gameplay effect is unknown.
 */
declare function SetScenarioPointFlag24(scenarioPoint: number | string, value: boolean): void;
/**
 * Writes the inverse of the supplied value to flag 25 on the scenario point.
 * @param scenarioPoint 64-bit identifier of an existing scenario point.
 * @param value true clears flag 25, false sets it. Its gameplay effect is unknown.
 */
declare function SetScenarioPointFlag25Inverted(scenarioPoint: number | string, value: boolean): void;
/**
 * Writes the inverse of the supplied value to flag 27 on the scenario point.
 * @param scenarioPoint 64-bit identifier of an existing scenario point.
 * @param value true clears flag 27, false sets it. Its gameplay effect is unknown.
 */
declare function SetScenarioPointFlag27Inverted(scenarioPoint: number | string, value: boolean): void;
/**
 * Sets a floating-point property of a scenario point.
 * @param scenarioPoint 64-bit identifier of an existing scenario point.
 * @param value Floating-point property value. Its units and useful range are unknown.
 */
declare function SetScenarioPointFloatProperty(scenarioPoint: number | string, value: number): void;
/**
 * Submits a count and a switch for a keyed reservation during ambient-ped setup.
 * @param key Lookup key for the selected registry. Its accepted keys are not known yet.
 * @param count Number of ambient ped slots requested.
 * @param enabled True requests the enabled state and false the disabled state.
 */
declare function SetScriptAmbientPedReservation(key: number, count: number, enabled: boolean): void;
/**
 * Links two different codes in the script context and sets the priority of the binding. The existing priority can affect updates.
 * @param sourceCode First code in the association.
 * @param targetCode Second code in the association.
 * @param priority Signed comparison value attached to the association.
 */
declare function SetScriptBindingPriority(sourceCode: number, targetCode: number, priority: number): void;
/**
 * Enables or clears selected camera-state flags for the active script context. Only the five lowest bits select flags.
 * @param mask Each set bit selects one flag to change.
 * @param enabled True requests the enabled state and false the disabled state.
 */
declare function SetScriptCameraFlags(mask: number | null, enabled: boolean): void;
/**
 * Selects the drawing layer for subsequent script graphics.
 * @param order Drawing layer index in the inclusive range 0-11.
 */
declare function SetScriptGfxDrawOrder(order: number): void;
/**
 * Selects the enable or disable path for a group record in the current script context.
 * @param recordCode Code identifying the requested record.
 * @param enabled Switch passed to the operation.
 */
declare function SetScriptGroupEnabled(recordCode: number, enabled: boolean): void;
/**
 * Releases one load reference to a game script by name hash. The last release allows its resources to be unloaded.
 * @param scriptHash Name or hash of the game script program.
 */
declare function SetScriptWithNameHashAsNoLongerNeeded(scriptHash: Hash): void;
/**
 * Updates the secondary wanted-level cap. A negative input restores the configured value.
 * @param limit Secondary wanted limit. A negative value restores the configured limit. This is not a star count.
 */
declare function SetSecondaryWantedLimit(limit: number): void;
/**
 * Sets repetition for a recorded task sequence.
 * @param sequenceId ID of a sequence recorded by the script. Use its returned ID.
 * @param repeatMode Repetition setting of the indexed sequence.
 */
declare function SetSequenceToRepeat(sequenceId: number, repeatMode: number): void;
/**
 * Sets whether the player's information card is shown.
 * @param player Local player index returned by GetPlayerIndex().
 * @param enabled true enables the named behaviour or flag. false clears it. Seen in the game: false, true.
 */
declare function SetShowInfoCard(player: number, enabled: boolean): void;
/**
 * Controls whether a vehicle can use its siren without a driver.
 * @param vehicle Handle of the vehicle whose audio behavior is affected.
 * @param enabled True enables the named behavior. False disables it. Seen in the game: false, true.
 */
declare function SetSirenWithNoDriver(vehicle: Vehicle, enabled: boolean): void;
/**
 * Sets the fill level of a player ability meter. The fraction is clamped to 0-1.
 * @param playerPed Current player character, normally PlayerPedId().
 * @param abilitySlot Index of an ability attached to the player character. Slot 0 is attested. Examples: 0.
 * @param meterFraction Unitless fill fraction, 0.0 empty and 1.0 full.
 */
declare function SetSpecialAbilityMeter(playerPed: Ped, abilitySlot: number, meterFraction: number): void;
/**
 * Selects a special-ability type for the player ped.
 * @param playerPed World ped controlled by the player. Use PlayerPedId().
 * @param abilityType Identifier of a special-ability type. Seen in the game: 2, 9.
 * @param abilitySlot Index of a special-ability slot on the player ped. Only use a known slot. Seen in the game: 0, 1.
 */
declare function SetSpecialAbilityType(playerPed: Ped, abilityType: number, abilitySlot: number): void;
/**
 * Adds or updates a speech event setting in the current context.
 * @param eventType Speech event type from one through ninety-six.
 * @param value Setting for this type, three has been observed.
 * @param enabled Switch passed to the operation.
 */
declare function SetSpeechEventOverride(eventType: number, value: number, enabled: boolean): void;
/**
 * Marks the ped as staged.
 * @param ped Ped being examined or modified. Use a live ped handle.
 */
declare function SetStagedPedFlag(ped: Ped): void;
/**
 * Sets the rate at which the ped spends stamina.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param multiplier Nonnegative stamina scaling factor. A negative input is ignored. Seen in the game: 1.
 */
declare function SetStaminaDepletionMultiplier(ped: Ped, multiplier: number): void;
/**
 * Sets the rate at which the ped regains stamina.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param multiplier Nonnegative stamina scaling factor. A negative input is ignored.
 */
declare function SetStaminaRechargeMultiplier(ped: Ped, multiplier: number): void;
/**
 * Writes a value of a state by its name.
 * @param stateName The name of a state: 'player:3', 'entity:16777223' or 'global'.
 * @param key The key.
 * @param value The value
 * @param replicated true for everyone, false for this side only.
 */
declare function SetStateBagValue(stateName: string, key: string, value: any, replicated: boolean): void;
/**
 * Gives back a dictionary of pictures loaded with RequestStreamedTxd.
 * @param dictionary Name of a dictionary of pictures, for example 'blips' (the icons of the map), or its number as a text. The names: pictures.md.
 */
declare function SetStreamedTxdAsNoLongerNeeded(dictionary: Hash): void;
/**
 * Sets or clears the selected bits on the current vehicle chase. Only the low 20 bits are used.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param flags What it must not do: add the numbers of numbers.md together, for example 1 (does not block the way).
 * @param enabled Enables the behaviour described here. Accepts true or false.
 */
declare function SetTaskVehicleChaseBehaviorFlag(ped: Ped, flags: number, enabled: boolean): void;
/**
 * Changes the driver's desired pursuit distance.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param distance Distance requested by the operation, in metres. Seen in the game: 25.
 */
declare function SetTaskVehicleChaseIdealPursuitDistance(ped: Ped, distance: number): void;
/**
 * Changes the protagonist's temper condition independently of the raw temper score.
 * @param characterHash Protagonist name or hash. Use "jason" (0x257E5BAC) or "lucia" (0x2FE5AF54).
 * @param temperCondition Temper condition. Known codes are 0 ordinary, 1 and 2 distressed variants, and 3 irredeemable.
 */
declare function SetTemperCondition(characterHash: Hash, temperCondition: number): void;
/**
 * Writes the protagonist's raw temper score. GetTemperLevel reflects the score's band.
 * @param characterHash Protagonist name or hash. Use "jason" (0x257E5BAC) or "lucia" (0x2FE5AF54).
 * @param temperScore Unitless temper score, including negative values. A complete valid interval is not confirmed yet.
 */
declare function SetTemperValue(characterHash: Hash, temperScore: number): void;
/**
 * Centres the next text.
 * @param centre true: centred on x.
 */
declare function SetTextCentre(centre: boolean): void;
/**
 * Sets the colour of the next text.
 * @param r Red, 0 to 255.
 * @param g Green, 0 to 255.
 * @param b Blue, 0 to 255.
 * @param a Opacity, 0 to 255.
 */
declare function SetTextColour(r: number, g: number, b: number, a: number): void;
/**
 * Gives the next text a shadow.
 */
declare function SetTextDropShadow(): void;
/**
 * Gives the next text a shadow.
 * @param distance 0: no shadow.
 */
declare function SetTextDropshadow(distance: number): void;
/**
 * Does nothing, as in the previous game: kept for the scripts that call it.
 */
declare function SetTextEdge(...args: any[]): void;
/**
 * The old name of BeginTextCommandDisplayText.
 * @param label STRING for a free text, or a key given to AddTextEntry.
 */
declare function SetTextEntry(label: string): void;
/**
 * Chooses the font of the next text.
 * @param font 0 ordinary, 1 handwriting, 4 narrow, 7 heavy
 */
declare function SetTextFont(font: number): void;
/**
 * Chooses the side the next text leans on.
 * @param side 0 centred, 1 left, 2 right.
 */
declare function SetTextJustification(side: number): void;
/**
 * Draws a black edge around the next text.
 */
declare function SetTextOutline(): void;
/**
 * Does nothing, as in the previous game: kept for the scripts that call it.
 */
declare function SetTextProportional(...args: any[]): void;
/**
 * Selects the render target for subsequent text draws.
 * @param renderId Identifier of the render surface for subsequent text.
 */
declare function SetTextRenderId(renderId: number): void;
/**
 * Makes the next text end at the right edge.
 * @param right true: ends at the right edge of SetTextWrap.
 */
declare function SetTextRightJustify(right: boolean): void;
/**
 * Sets the size of the next text.
 * @param scale Read and ignored.
 * @param size The size: 0.35 for a small text, 1.0 for a title.
 */
declare function SetTextScale(scale: number, size: number): void;
/**
 * Sets the edges of the next text.
 * @param left The left edge, from 0 to 1.
 * @param right The right edge, from 0 to 1: the text goes to the next line there.
 */
declare function SetTextWrap(left: number, right: number): void;
/**
 * Sets whether the current script may be paused.
 * @param enabled True enables the named behavior. False disables it. Seen in the game: false.
 */
declare function SetThisScriptCanBePaused(enabled: boolean): void;
/**
 * Sets the simulation time multiplier. A value of 1 selects normal speed.
 * @param timeScale Unitless speed multiplier. Values 0.1 and 0.5 slow time. A value of 1 selects normal speed. Seen in the game: 1.0, 0.1, 0.5.
 */
declare function SetTimeScale(timeScale: number): void;
/**
 * Puts a filter on the whole picture: colour, light, fog, sharpness. One at a time, a new one replaces the last.
 * @param modifier The filter, by its name or its hash: the 4,326 of the game are in screen-filters.md. For example 'EquipmentNightVision', 'Equipment_CCTVLens', 'ARCADE_SUR_1_LF' (mist) or 'ARCADE_SUR_H_1' (red, dying).
 */
declare function SetTimecycleModifier(modifier: Hash): void;
/**
 * Sets the blend strength of the active screen filter (a "timecycle modifier").
 * @param strength Blend weight. Zero removes the contribution and 1 denotes full strength. The accepted interval is not confirmed yet. Seen in the game: 1.
 */
declare function SetTimecycleModifierStrength(strength: number): void;
/**
 * Sets the ped's total damage value attributed to AI.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param damage Damage amount associated with this operation. The scale is not confirmed yet. Seen in the game: 1.
 */
declare function SetTotalPedDamageFromAi(ped: Ped, damage: number): void;
/**
 * Sets the world position and radius of a visibility tracking point.
 * @param point Tracking handle returned by CreateTrackedPoint.
 * @param position World position in metres, in x, y, z order.
 * @param radius Sphere or interaction radius in world metres. Use a nonnegative distance. Seen in the game: 5, 7.5, 10.
 */
declare function SetTrackedPointInfo(point: number, position: Place, radius: number): void;
/**
 * Sets the train's requested cruise speed.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param speed Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
 */
declare function SetTrainCruiseSpeed(vehicle: Vehicle, speed: number): void;
/**
 * Requests departure of the train from its station.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 */
declare function SetTrainLeaveStation(vehicle: Vehicle): void;
/**
 * Sets the train's running speed.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param speed Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
 */
declare function SetTrainSpeed(vehicle: Vehicle, speed: number): void;
/**
 * Controls scheduled station stops for the train.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param enabled Enables the behaviour described here. Accepts true or false.
 */
declare function SetTrainStopsForStations(vehicle: Vehicle, enabled: boolean): void;
/**
 * Fades out the current screen filter (a "timecycle modifier") over the supplied interval.
 * @param transitionTime Positive blend interval. The game divides its strength by this value. The time unit is not confirmed yet. Seen in the game: 3.
 */
declare function SetTransitionOutOfTimecycleModifier(transitionTime: number): void;
/**
 * Starts a transition to a screen filter (a "timecycle modifier"), by its name.
 * @param modifierHash 32-bit name hash of the filter.
 * @param transitionTime Positive blend interval. The game divides its strength by this value. The time unit is not confirmed yet.
 */
declare function SetTransitionTimecycleModifier(modifierHash: Hash, transitionTime: number): void;
/**
 * Sets one configuration bit on a transport. Read the same flag to check the result.
 * @param transport Live transport entity whose seats or configuration are being used.
 * @param configFlag The setting of the vehicle, by its number, from 0 to 96: numbers.md says what those we know do, for example 27 (the player cannot get in).
 * @param enabled True enables the named setting and false clears it.
 */
declare function SetTransportConfigFlag(transport: Entity, configFlag: number, enabled: boolean): void;
/**
 * Controls whether AI occupants can use exclusive seats.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param enabled Enables the behaviour described here. Accepts true or false.
 */
declare function SetVehicleAiCanUseExclusiveSeats(vehicle: Vehicle, enabled: boolean): void;
/**
 * Controls whether homing missiles can lock onto the vehicle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param enabled Enables the behaviour described here. Accepts true or false.
 */
declare function SetVehicleAllowHomingMissleLockon(vehicle: Vehicle, enabled: boolean): void;
/**
 * Releases the script's claim on a vehicle and can clear the supplied reference.
 * @param vehicleRef Storage containing the current 16-byte reference. The operation can clear it.
 */
declare function SetVehicleAsNoLongerNeeded(vehicleRef: Vehicle): void;
/**
 * Changes automatic vehicle attachment behaviour.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param enabled Enables the behaviour described here. Accepts true or false.
 * @param attachOption Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function SetVehicleAutomaticallyAttaches(vehicle: Vehicle, enabled: boolean, attachOption?: boolean): void;
/**
 * Sets bodywork condition as a fraction of full health.
 * @param vehicle Vehicle whose body condition should change.
 * @param bodyHealth Relative body health. Use 1 to request an undamaged body. The reading can differ from the requested value.
 */
declare function SetVehicleBodyHealth(vehicle: Vehicle, bodyHealth: number): void;
/**
 * Controls whether the vehicle can be selected as a target.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param enabled Enables the behaviour described here. Accepts true or false.
 */
declare function SetVehicleCanBeTargetted(vehicle: Vehicle, enabled: boolean): void;
/**
 * Controls whether damage can appear on the vehicle.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param canBeDamaged true permits visible vehicle damage, false suppresses its visual effect.
 */
declare function SetVehicleCanBeVisiblyDamaged(vehicle: Vehicle, canBeDamaged: boolean): void;
/**
 * Controls whether the vehicle can break.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param canBreak true allows breakage, false prevents it.
 */
declare function SetVehicleCanBreak(vehicle: Vehicle, canBreak: boolean): void;
/**
 * Overrides the part damage threshold without directly changing accumulated damage.
 * @param vehicle Vehicle to inspect or change.
 * @param componentKey Key of a component fitted to this model.
 * @param threshold Positive threshold. The model value removes the override.
 */
declare function SetVehicleComponentDamageThreshold(vehicle: Vehicle, componentKey: Hash, threshold: number): void;
/**
 * Sets persistence options for conversations in vehicles.
 * @param persist Switch for preserving a vehicle conversation. The circumstances covered are not confirmed yet.
 * @param filterA Independent filtering switch at this position. Its selection rule is not confirmed yet.
 * @param filterB Independent filtering switch at this position. Its selection rule is not confirmed yet.
 */
declare function SetVehicleConversationsPersist(persist: boolean, filterA: boolean, filterB: boolean): void;
/**
 * Sets persistent density caps for moving and parked vehicles together.
 * @param maximum Persistent density cap as a fraction. 1.0 restores the normal cap.
 */
declare function SetVehicleDensityLimits(maximum: number): void;
/**
 * Scales moving and parked vehicle population for this frame.
 * @param multiplier Unitless population multiplier. 1 is normal density and 0 requests suppression for this frame.
 */
declare function SetVehicleDensityMultiplierThisFrame(multiplier: number): void;
/**
 * Sets the amount of dirt on the vehicle.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param dirtLevel Dirt fraction, 0.0 clean through 1.0 dirty. Values are clamped.
 */
declare function SetVehicleDirtLevel(vehicle: Vehicle, dirtLevel: number): void;
/**
 * Breaks an intact door. True removes the part. False allows it to fall off if the vehicle supports it.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param doorIndex Index of a door fitted to this model. Available doors depend on the vehicle.
 * @param removeDoor true: the door disappears
 */
declare function SetVehicleDoorBroken(vehicle: Vehicle, doorIndex: number, removeDoor: boolean): void;
/**
 * Sets the door opening from 0 to 1. A zero skipReset first tries to restore a broken door. Any other value skips this step.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param doorIndex Index of a door fitted to this model. Available doors depend on the vehicle.
 * @param skipReset 0: puts a broken door back first
 * @param openRatio How far it opens, from 0 to 1.
 */
declare function SetVehicleDoorControl(vehicle: Vehicle, doorIndex: number, skipReset: number, openRatio: number): void;
/**
 * If close is true, closes the door with closeOption and ignores latchFlag. Otherwise, sets the latch with latchFlag and ignores closeOption. Broken doors are skipped.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param doorIndex Index of a door fitted to this model. Available doors depend on the vehicle.
 * @param close Requests closure. Accepts true or false.
 * @param latchFlag The state of the latch, when close is false.
 * @param closeOption Passed on to the closing.
 */
declare function SetVehicleDoorLatched(vehicle: Vehicle, doorIndex: number, close: boolean, latchFlag: boolean, closeOption?: boolean): void;
/**
 * Opens one of the vehicle's doors.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param doorIndex The door, by its number: numbers.md has them all. 0 is the front left one
 * @param loose Loose-door option. false is used for normal opening. The effect of true is not confirmed yet.
 * @param instantly true requests an immediate change, false allows the normal transition.
 */
declare function SetVehicleDoorOpen(vehicle: Vehicle, doorIndex: number, loose: boolean, instantly: boolean): void;
/**
 * Closes one vehicle door.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param doorIndex Door fitted on this model. Index 0 is the front left door. Indices 0-5 are commonly used.
 * @param instantly true requests an immediate change, false allows the normal transition.
 */
declare function SetVehicleDoorShut(vehicle: Vehicle, doorIndex: number, instantly: boolean): void;
/**
 * Changes the lock state of the vehicle's doors.
 * @param vehicle Use an existing vehicle with a door component.
 * @param lockStatus The lock code, 0 to 20 (others are ignored). 1 unlocks
 */
declare function SetVehicleDoorsLocked(vehicle: Vehicle, lockStatus: number): void;
/**
 * Closes all doors on the vehicle.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param instantly true requests an immediate change, false allows the normal transition.
 */
declare function SetVehicleDoorsShut(vehicle: Vehicle, instantly: boolean): void;
/**
 * Changes the destination of the vehicle's current driving task.
 * @param vehicle Handle of the target vehicle.
 * @param destination New world destination.
 */
declare function SetVehicleDriveTaskDestination(vehicle: Vehicle, destination: Place): void;
/**
 * Updates the destination vector for the vehicle's current driving task and marks that destination as active.
 * @param vehicle Handle of the target vehicle.
 * @param destination Destination in world coordinates in x, y, z order.
 */
declare function SetVehicleDrivingTaskDestination(vehicle: Vehicle, destination: Place): void;
/**
 * Controls whether the engine can deteriorate.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param canDegrade true allows engine wear and degradation.
 */
declare function SetVehicleEngineCanDegrade(vehicle: Vehicle, canDegrade: boolean): void;
/**
 * Sets engine condition as a fraction of full health.
 * @param vehicle Vehicle whose engine parts should be updated.
 * @param engineHealth Relative engine health. Use 1 for undamaged and 0 for full damage on the normal scale. Stay between 0 and 1.
 */
declare function SetVehicleEngineHealth(vehicle: Vehicle, engineHealth: number): void;
/**
 * Starts or stops the engine and controls automatic restart.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param on true starts the engine, false stops it.
 * @param instantly true requests an immediate change, false allows the normal transition.
 * @param disableAutoStart true prevents automatic restart.
 */
declare function SetVehicleEngineOn(vehicle: Vehicle, on: boolean, instantly: boolean, disableAutoStart: boolean): void;
/**
 * Designates an exclusive driver for the vehicle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param driver Character designated as the driver.
 * @param driverIndex Index for the driver assignment. Zero has been observed.
 */
declare function SetVehicleExclusiveDriver(vehicle: Vehicle, driver: Ped, driverIndex?: number): void;
/**
 * Controls whether heavy explosive damage can make the vehicle explode.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param enabled Enables the behaviour described here. Accepts true or false.
 */
declare function SetVehicleExplodesOnHighExplosionDamage(vehicle: Vehicle, enabled: boolean): void;
/**
 * Repairs the vehicle's engine and bodywork.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 */
declare function SetVehicleFixed(vehicle: Vehicle): void;
/**
 * Sets speed along the vehicle's forward axis. Zero stops it.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param speed Forward speed in metres per second. 0 stops the vehicle.
 */
declare function SetVehicleForwardSpeed(vehicle: Vehicle, speed: number): void;
/**
 * Changes a vehicle lighting setting. Its effect on the high beams is not confirmed yet.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param enabled true enables the stated behaviour, false disables it.
 */
declare function SetVehicleFullbeam(vehicle: Vehicle, enabled: boolean): void;
/**
 * Enables or disables vehicle generators for a named region.
 * @param regionHash Name or hash of an existing generator region.
 * @param enabled true enables the stated behaviour, false disables it.
 * @param option Additional option. Its gameplay effect remains unknown.
 */
declare function SetVehicleGeneratorsActiveForRegion(regionHash: Hash, enabled: boolean, option?: boolean): void;
/**
 * Enables or disables gravity on the vehicle.
 * @param vehicle Vehicle to inspect or change.
 * @param enabled True enables it. False disables it.
 */
declare function SetVehicleGravity(vehicle: Vehicle, enabled: boolean): void;
/**
 * Applies or releases the vehicle's handbrake.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param enabled true enables the stated behaviour, false disables it.
 */
declare function SetVehicleHandbrake(vehicle: Vehicle, enabled: boolean): void;
/**
 * Sets the marker that tracks whether a player has owned this vehicle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param owned Marks the vehicle as previously owned. Accepts true or false.
 */
declare function SetVehicleHasBeenOwnedByPlayer(vehicle: Vehicle, owned: boolean): void;
/**
 * Enables or disables strengthened axles on the vehicle.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param strongAxles true selects reinforced axles.
 */
declare function SetVehicleHasStrongAxles(vehicle: Vehicle, strongAxles: boolean): void;
/**
 * Controls whether the vehicle's lights are unbreakable.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param unbreakable true makes vehicle lights unbreakable.
 */
declare function SetVehicleHasUnbreakableLights(vehicle: Vehicle, unbreakable: boolean): void;
/**
 * Changes one of a vehicle's two turn indicators.
 * @param vehicle Live vehicle whose component or surface the operation accesses.
 * @param side Side selector. False and true address the two indicators separately. Their left/right order is not confirmed yet.
 * @param enabled True enables the named setting and false clears it.
 */
declare function SetVehicleIndicatorLights(vehicle: Vehicle, side: boolean, enabled: boolean): void;
/**
 * Applies a lock state to one door on the vehicle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param doorIndex Index of a door fitted to this model. Available doors depend on the vehicle. Seen in the game: 5, 1, 3, 0, 2.
 * @param lockState Door lock state code. The set of usable states can depend on the door. Seen in the game: 2, 1, 7, 5.
 */
declare function SetVehicleIndividualDoorsLocked(vehicle: Vehicle, doorIndex: number, lockState: number): void;
/**
 * Controls whether the vehicle influences the wanted level.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param enabled Enables the behaviour described here. Accepts true or false.
 */
declare function SetVehicleInfluencesWantedLevel(vehicle: Vehicle, enabled: boolean): void;
/**
 * Switches the light inside the vehicle on or off.
 * @param vehicle Vehicle to inspect or change.
 * @param enabled True enables it. False disables it.
 */
declare function SetVehicleInteriorlight(vehicle: Vehicle, enabled: boolean): void;
/**
 * Controls whether the player can consider the vehicle as a candidate.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param considered true marks the vehicle as eligible for consideration by the player. The affected interactions are not confirmed yet.
 */
declare function SetVehicleIsConsideredByPlayer(vehicle: Vehicle, considered: boolean): void;
/**
 * Sets the vehicle's stolen flag.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param stolen Marks the vehicle as stolen. Accepts true or false.
 */
declare function SetVehicleIsStolen(vehicle: Vehicle, stolen: boolean): void;
/**
 * Controls whether the engine stays on when the vehicle is abandoned.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param enabled Enables the behaviour described here. Accepts true or false.
 */
declare function SetVehicleKeepEngineOnWhenAbandoned(vehicle: Vehicle, enabled: boolean): void;
/**
 * Applies an indexed setting within one of four vehicle groups. Group indices greater than 3 are rejected.
 * @param vehicle Vehicle affected by the command.
 * @param groupIndex Group from 0 through 3.
 * @param itemIndex Selection from 0 through 2, replaced by zero above that range.
 * @param value 32-bit integer. Its domain is not confirmed yet.
 */
declare function SetVehicleLightGroupMode(vehicle: Vehicle, groupIndex: number, itemIndex: number, value: number): void;
/**
 * Lights or turns off a group of lights of a vehicle, whatever the game would do: the neons with the engine off, for example.
 * @param vehicle The vehicle.
 * @param group The group of lights: 0x7A890C87 neons, 0xE3A0BAC9 high beams, 0xBD3F844B roof lights, 0x3A6B40DB auxiliary lights, 0x9A7EC23C fog lights, 0x964DEABD lights off.
 * @param on true lights the group, false turns it off.
 */
declare function SetVehicleLightGroupOn(vehicle: Vehicle, group: Hash, on: boolean): void;
/**
 * Selects automatic, forced-off or forced-on headlights.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param lightMode 0 lets the game decide, 1 forces off, 2 forces on.
 */
declare function SetVehicleLights(vehicle: Vehicle, lightMode: number): void;
/**
 * Allows automatic braking and cuts the throttle under certain driving conditions. It does not set a speed limit.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param enabled Enables the behaviour described here. Accepts true or false.
 */
declare function SetVehicleLimitSpeedWhenPlayerInactive(vehicle: Vehicle, enabled: boolean): void;
/**
 * Changes the vehicle's level-of-detail multiplier.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param multiplier Unitless scale factor for the detail setting.
 */
declare function SetVehicleLodMultiplier(vehicle: Vehicle, multiplier: number): void;
/**
 * Fits a part to a vehicle: rims, bodywork, paint, livery, nitrous...
 * @param vehicle Number of the vehicle.
 * @param mod The part: its name, for example rim_street_003, or its key, as GetVehicleMod returns it.
 */
declare function SetVehicleMod(vehicle: Vehicle, mod: Hash): void;
/**
 * Sets the amount of mud on the vehicle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param level Fraction from 0 (none) to 1 (maximum). Seen in the game: 0.
 */
declare function SetVehicleMudLevel(vehicle: Vehicle, level: number): void;
/**
 * Controls whether ambient characters can steal this vehicle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param disabled Suppresses the behaviour described here. Accepts true or false.
 */
declare function SetVehicleNotStealableAmbiently(vehicle: Vehicle, disabled: boolean): void;
/**
 * Writes the plate of a vehicle.
 * @param vehicle The vehicle.
 * @param text 8 letters, digits or spaces at most
 * @returns false when the text does not fit, or when the vehicle is not complete yet.
 */
declare function SetVehicleNumberPlateText(vehicle: Vehicle, text: string): boolean;
/**
 * Attempts to settle the vehicle on its wheels on the ground.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @returns true if the vehicle was placed on the ground, otherwise false.
 */
declare function SetVehicleOnGroundProperly(vehicle: Vehicle): boolean;
/**
 * Sets the health fraction of the fuel tank.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param health Requested fuel-tank health fraction. Use 1 for an undamaged tank.
 */
declare function SetVehiclePetrolTankHealth(vehicle: Vehicle, health: number): void;
/**
 * Controls use of the vehicle as cover.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param enabled Enables the behaviour described here. Accepts true or false.
 * @param coverOption Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function SetVehicleProvidesCover(vehicle: Vehicle, enabled: boolean, coverOption?: boolean): void;
/**
 * Forces a road link for the vehicle using two positions.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param startPosition World position at the start of the segment.
 * @param endPosition World position at the end of the segment.
 */
declare function SetVehicleRoadLinkForced(vehicle: Vehicle, startPosition: Place, endPosition: Place): void;
/**
 * Directs shooting from a vehicle towards a target.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetEntity Entity used as the target or reference for the action.
 * @param aimPosition World position used for aiming.
 * @param modeSwitch Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param firingOption Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function SetVehicleShootAtTarget(ped: Ped, targetEntity: Entity, aimPosition: Place, modeSwitch: boolean, firingOption?: boolean): void;
/**
 * Sets the vehicle siren mode. Ignores invalid modes.
 * @param vehicle Vehicle to inspect or change.
 * @param sirenMode Mode from 0 to 5. Use zero to turn off.
 * @param itemIndex Selection from 0 to 2. Other values select zero.
 * @param value Mode option. Range unknown.
 */
declare function SetVehicleSirenMode(vehicle: Vehicle, sirenMode: number, itemIndex: number, value: number): void;
/**
 * Controls whether the vehicle remains frozen during cleanup.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param enabled Enables the behaviour described here. Accepts true or false.
 */
declare function SetVehicleStaysFrozenWhenCleanedUp(vehicle: Vehicle, enabled: boolean): void;
/**
 * Sets the vehicle's steering bias.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param steeringBias Signed steering correction. Its full range is not confirmed yet.
 */
declare function SetVehicleSteerBias(vehicle: Vehicle, steeringBias: number): void;
/**
 * Controls immediate stopping of the vehicle when its player is inactive.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param enabled Enables the behaviour described here. Accepts true or false.
 */
declare function SetVehicleStopInstantlyWhenPlayerInactive(vehicle: Vehicle, enabled: boolean): void;
/**
 * Changes the vehicle's strengthened state.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param enabled Enables the behaviour described here. Accepts true or false.
 */
declare function SetVehicleStrong(vehicle: Vehicle, enabled: boolean): void;
/**
 * Applies a three-channel tint to the vehicle. The affected surface is not confirmed yet.
 * @param vehicle Live vehicle whose component or surface the operation accesses.
 * @param red Colour channel intensity, 0-255.
 * @param green Colour channel intensity, 0-255.
 * @param blue Colour channel intensity, 0-255.
 */
declare function SetVehicleTintRgb(vehicle: Vehicle, red: number, green: number, blue: number): void;
/**
 * Bursts a tyre.
 * @param vehicle The vehicle.
 * @param wheelIndex Wheel index from 0 to 7.
 * @param onRim true: the tyre comes off the rim.
 * @param damage Health taken from the tyre, which has 1000.
 */
declare function SetVehicleTyreBurst(vehicle: Vehicle, wheelIndex: number, onRim: boolean, damage?: number): void;
/**
 * Selects a vehicle component through a lookup table and clears state on that component. Only the low byte selects the entry. This may repair a tyre.
 * @param vehicle Vehicle whose component is accessed.
 * @param componentIndex Selects the component. Unsigned integer input. Which values are valid is not known yet.
 */
declare function SetVehicleTyreFixed(vehicle: Vehicle, componentIndex: number): void;
/**
 * Controls whether the vehicle's tyres can burst.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param enabled Enables the behaviour described here. Accepts true or false.
 */
declare function SetVehicleTyresCanBurst(vehicle: Vehicle, enabled: boolean): void;
/**
 * Sets the vehicle's undriveable state.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param disabled Suppresses the behaviour described here. Accepts true or false.
 */
declare function SetVehicleUndriveable(vehicle: Vehicle, disabled: boolean): void;
/**
 * Offsets the path used during vehicle waypoint playback.
 * @param vehicle Vehicle to inspect or change.
 * @param offset Signed route offset. Unit not confirmed yet.
 */
declare function SetVehicleWaypointPlaybackOffset(vehicle: Vehicle, offset: number): void;
/**
 * Sets the vehicle's wetness level.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param level Fraction from 0 (none) to 1 (maximum). Seen in the game: 0.
 */
declare function SetVehicleWetLevel(vehicle: Vehicle, level: number): void;
/**
 * Controls whether the vehicle's wheels can break.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param canBreak true allows breakage, false prevents it.
 */
declare function SetVehicleWheelsCanBreak(vehicle: Vehicle, canBreak: boolean): void;
/**
 * Controls whether wheels can separate when the vehicle explodes.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param enabled Enables the behaviour described here. Accepts true or false.
 */
declare function SetVehicleWheelsCanBreakOffWhenBlowUp(vehicle: Vehicle, enabled: boolean): void;
/**
 * Chooses how far the voice of this player carries: the server gives each reach its distance.
 * @param reach `whisper`, `talk` or `shout`.
 * @returns done (boolean) - false without voice chat.
 */
declare function SetVoiceReach(reach: string): boolean;
/**
 * Moves the volume's center and reports whether the move was accepted.
 * @param volume Handle of a world volume, as returned by a volume creation call.
 * @param position World-space location as x, y and z in metres.
 * @returns True when the engine accepts the operation, otherwise false.
 */
declare function SetVolumeCoords(volume: number, position: Place): boolean;
/**
 * Sets a keyed value on a volume. Creates the component if needed.
 * @param volumeId Volume to update.
 * @param entryKey Key of the entry to find or create.
 * @param value Value to store in the entry.
 * @returns Boolean.
 */
declare function SetVolumeEntryValue(volumeId: number, entryKey: Hash, value: number): boolean;
/**
 * Sets the volume orientation and reports whether the change was accepted.
 * @param volume Handle of a world volume, as returned by a volume creation call.
 * @param rotation Rotation about the three local axes, in degrees. The axis order is not confirmed yet.
 * @returns True when the engine accepts the operation, otherwise false.
 */
declare function SetVolumeRotation(volume: number, rotation: Place): boolean;
/**
 * Changes scale on the volume's three axes and reports success.
 * @param volume Handle of a world volume, as returned by a volume creation call.
 * @param scale Scale along the volume's three local axes. How each component maps to full or half extents depends on the shape.
 * @returns True when the engine accepts the operation, otherwise false.
 */
declare function SetVolumeScale(volume: number, scale: Place): boolean;
/**
 * Passes a position to the volume shape and notifies its owner.
 * @param volumeId Volume whose shape is updated.
 * @param position Position passed to the shape.
 */
declare function SetVolumeShapePosition(volumeId: number, position: Place): void;
/**
 * Sets the wanted level for the player character.
 * @param playerPed Ped controlled by the player. Obtain it with PlayerPedId().
 * @param wantedLevel Wanted stars from 0 through 6.
 */
declare function SetWantedLevelForPed(playerPed: Ped, wantedLevel: number): void;
/**
 * Clears the current map waypoint.
 */
declare function SetWaypointOff(): void;
/**
 * Changes the weather to the selected weather type.
 * @param weatherType The weather, by its name or its hash: weather.md has the 60 of them, for example "AM_Clear" or "AM_Thunder_Storm". Even an unknown one can reset the pending settings.
 * @param optionA With optionB true and no transition: sets the weather at once. Alone: looks for this weather in the game's schedule, with no effect if it is not there. Both false: nothing changes.
 * @param optionB See optionA. Alone: keeps the requested weather in memory without changing the one you see.
 * @param transition true, with a duration: moves gradually to this weather
 * @param duration How long the transition takes, in seconds. 0: no transition, even when transition is true. Never negative.
 * @param optionE Counts only without a transition, with optionA and optionB true. What it looks like is unknown.
 * @param optionF true resets two values related to rain. What they look like is unknown.
 */
declare function SetWeatherType(weatherType: Hash, optionA: boolean | null, optionB: boolean | null, transition: boolean, duration: number, optionE?: boolean, optionF?: boolean): void;
/**
 * Freezes or resumes weather progression.
 * @param frozen True holds the weather progression. False releases it.
 */
declare function SetWeatherTypeFrozen(frozen: boolean): void;
/**
 * Sets a named whistle configuration value on a ped.
 * @param ped Ped whose speech, audio or path state is used. Supply a live ped handle.
 * @param configHash Name key of the whistle parameter to adjust.
 * @param value Floating-point whistle parameter. Its units depend on the configuration key.
 */
declare function SetWhistleConfigForPed(ped: Ped, configHash: Hash, value: number): void;
/**
 * Sets wind speed. A negative value clears the override.
 * @param windSpeed Wind speed override. A negative value releases it. Physical speed units are not confirmed yet.
 */
declare function SetWindSpeed(windSpeed: number): void;
/**
 * Registers a timer value for an identifier using the same writer as the relative-deadline request.
 * @param eventId Key of the event to schedule.
 * @param deadline Absolute deadline using the same time base as the timer.
 */
declare function SetWorldEventDeadline(eventId: number, deadline: number): void;
/**
 * Sets the three possible delays for a world event rule. A selector picks which one to use.
 * @param eventId Key of the event whose delays are being configured.
 * @param ruleKey Key selecting a delay rule within the group.
 * @param firstDelay Relative delay for selector 0 in game clock units.
 * @param secondDelay Relative delay for selector 1 in game clock units.
 * @param thirdDelay Relative delay for selector 2 in game clock units.
 */
declare function SetWorldEventDelays(eventId: number, ruleKey: number, firstDelay: number, secondDelay: number, thirdDelay: number): void;
/**
 * Sets an absolute deadline for a world event entry.
 * @param eventKey Key returned by the instance state query.
 * @param selector Selector byte associated with the instance.
 * @param deadline Target game timer value in milliseconds.
 */
declare function SetWorldEventInstanceDeadline(eventKey: number, selector: number, deadline: number): void;
/**
 * Sets three instance delays for a world event group and rule.
 * @param groupKey Key for the instance rule group.
 * @param ruleKey Key selecting a delay rule within the group.
 * @param firstDelay Relative delay for selector 0 in game clock units.
 * @param secondDelay Relative delay for selector 1 in game clock units.
 * @param thirdDelay Relative delay for selector 2 in game clock units.
 */
declare function SetWorldEventInstanceDelays(groupKey: number, ruleKey: number, firstDelay: number, secondDelay: number, thirdDelay: number): void;
/**
 * Shakes a camera made by a script.
 * @param camera A camera made by a script.
 * @param shakeHash The shake: camera-shakes.md has the list, for example "HAND_SHAKE".
 * @param amplitude How strong: 1.0 for the shake as it is made, less to soften it.
 */
declare function ShakeCam(camera: Cam, shakeHash: Hash, amplitude: number): void;
/**
 * Starts a cinematic camera shake.
 * @param shakeHash Shake preset hash.
 * @param amplitude Shake intensity.
 */
declare function ShakeCinematicCam(shakeHash: Hash, amplitude: number): void;
/**
 * Shakes the gameplay camera.
 * @param shakeHash The shake: camera-shakes.md has the list, for example "MELEE_KNOCKOUT_SHAKE" or "DRUNK_SHAKE".
 * @param amplitude How strong: 1.0 for the shake as the game made it, 0.5 for half, 2.0 for twice.
 */
declare function ShakeGameplayCam(shakeHash: Hash, amplitude: number): void;
/**
 * Starts a global script camera shake.
 * @param shakeHash Shake preset hash.
 * @param amplitude Shake intensity.
 */
declare function ShakeScriptGlobal(shakeHash: Hash, amplitude: number): void;
/**
 * Requests a simulated shot between two world coordinates.
 * @param start Starting point in world coordinates.
 * @param destination Endpoint in world coordinates.
 * @param damage Simulated damage magnitude associated with the shot.
 * @param shotOption Additional simulated shot switch. What it does is not known yet.
 * @param weaponHash 32-bit key selecting the simulated projectile or weapon type.
 * @param owner Ped credited with the shot. The lookup expects a valid ped.
 * @param audible Candidate switch for audible projectile effects.
 * @param speed Simulated projectile speed. Its physical unit and accepted bounds are not confirmed yet.
 * @param shotFlag Additional simulated shot switch. What it does is not known yet.
 */
declare function ShootSingleBulletBetweenCoords(start: Place, destination: Place, damage: number, shotOption: boolean, weaponHash: Hash, owner: Entity, audible: boolean, speed: number, shotFlag: boolean): void;
/**
 * Requests a simulated shot between two points with an entity exclusion.
 * @param start Starting point in world coordinates.
 * @param destination Endpoint in world coordinates.
 * @param damage Simulated damage magnitude associated with the shot.
 * @param shotOption Additional simulated shot switch. What it does is not known yet.
 * @param weaponHash 32-bit key selecting the simulated projectile or weapon type.
 * @param owner Ped credited with the shot. The lookup expects a valid ped.
 * @param audible Candidate switch for audible projectile effects.
 * @param speed Simulated projectile speed. Its physical unit and accepted bounds are not confirmed yet.
 * @param shotFlag Additional simulated shot switch. What it does is not known yet.
 * @param ignoreEntity Entity reference to exclude from the query or simulation, subject to confirmation for this variant.
 * @param secondaryEntity Second entity resolved while processing the shot. It likely provides an extra filter.
 */
declare function ShootSingleBulletBetweenCoordsIgnoreEntity(start: Place, destination: Place, damage: number, shotOption: boolean, weaponHash: Hash, owner: Entity, audible: boolean, speed: number, shotFlag: boolean, ignoreEntity: Entity, secondaryEntity: Entity): void;
/**
 * Requests a simulated shot with an entity exclusion and additional filtering switches.
 * @param start Starting point in world coordinates.
 * @param destination Endpoint in world coordinates.
 * @param damage Simulated damage magnitude associated with the shot.
 * @param shotOption Additional simulated shot switch. What it does is not known yet.
 * @param weaponHash 32-bit key selecting the simulated projectile or weapon type.
 * @param owner Ped credited with the shot. The lookup expects a valid ped.
 * @param audible Candidate switch for audible projectile effects.
 * @param speed Simulated projectile speed. Its physical unit and accepted bounds are not confirmed yet.
 * @param ignoreEntity Entity reference to exclude from the query or simulation, subject to confirmation for this variant.
 * @param filterA Independent filtering switch at this position. Its selection rule is not confirmed yet.
 * @param filterB Independent filtering switch at this position. Its selection rule is not confirmed yet.
 * @param filterC Independent filtering switch at this position. Its selection rule is not confirmed yet.
 * @param secondaryEntity Second entity resolved while processing the shot. It likely provides an extra filter.
 */
declare function ShootSingleBulletBetweenCoordsIgnoreEntityNew(start: Place, destination: Place, damage: number, shotOption: boolean, weaponHash: Hash, owner: Entity, audible: boolean, speed: number, ignoreEntity: Entity, filterA: boolean, filterB: boolean, filterC: boolean, secondaryEntity: Entity): void;
/**
 * Requests a shot toward the specified point and returns the associated object reference when available, or zero.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param position World coordinates of the point, in metres.
 * @param triggerOption Additional trigger switch. What each state does is not known yet.
 * @param triggerValue Additional trigger value parameter. Its interpretation and accepted range are not confirmed yet.
 * @param triggerMode Additional trigger mode parameter. Its interpretation and accepted range are not confirmed yet.
 * @param triggerScale Additional trigger scale parameter. Its interpretation and accepted range are not confirmed yet.
 * @returns The entity, or 0.
 */
declare function ShootTriggerAtCoords(ped: Ped, position: Place, triggerOption: boolean, triggerValue: number, triggerMode: number, triggerScale: number): Entity;
/**
 * Reports whether the time display uses a 24-hour clock.
 * @returns True if the time display uses a 24-hour clock, otherwise false.
 */
declare function ShouldUse24HourClock(): boolean;
/**
 * Reports whether the current measurement preference is metric.
 * @returns True if the current measurement preference is metric, otherwise false.
 */
declare function ShouldUseMetricMeasurements2(): boolean;
/**
 * Reports whether temperatures are displayed in metric units.
 * @returns True if temperatures are displayed in metric units, otherwise false.
 */
declare function ShouldUseMetricTemperature(): boolean;
/**
 * Reports whether the display preference uses metric units for weight.
 * @returns True if the display preference uses metric units for weight, otherwise false.
 */
declare function ShouldUseMetricWeight(): boolean;
/**
 * Shuts the game's loading screen down, and the server's loading screen with it (the page declared by a resource with loadscreen), unless that resource declares loadscreen_manual_shutdown 'yes'. If the game's sound was cut for the start, it comes back at the same time.
 */
declare function ShutdownLoadingScreen(): void;
/**
 * Closes the server's loading screen at once, with a short fade, even when its resource declares loadscreen_manual_shutdown 'yes'.
 */
declare function ShutdownLoadingScreenNui(): void;
/**
 * Simulates movement input at a specified speed and heading.
 * @param player Local player index returned by GetPlayerIndex().
 * @param speed Movement speed used by this calculation or simulated input. The unit is not confirmed yet.
 * @param durationMs Duration in milliseconds.
 * @param heading Desired heading. Units depend on the movement operation.
 * @param gaitOptionA Additional gait a switch. What each state does is not known yet.
 * @param gaitOptionB Additional gait b switch. What each state does is not known yet. Seen in the game: false.
 */
declare function SimulatePlayerInputGait(player: number, speed: number, durationMs: number, heading: number, gaitOptionA?: boolean, gaitOptionB?: boolean): void;
/**
 * Creates a simulated route between two world positions and returns its handle.
 * @param start Starting point in world coordinates.
 * @param destination Endpoint in world coordinates.
 * @returns The newly allocated simulated route handle.
 */
declare function SimulatedRouteCreate(start: Place, destination: Place): number;
/**
 * Deletes the specified simulated route.
 * @param route Identifier returned by SimulatedRouteCreate.
 */
declare function SimulatedRouteDelete(route: number): void;
/**
 * Checks for a live simulated route. The invalid handle -1 returns false.
 * @param route Identifier returned by SimulatedRouteCreate.
 * @returns True for an existing simulated route, false for an invalid handle.
 */
declare function SimulatedRouteExists(route: number): boolean;
/**
 * Reports whether a simulated route is loaded.
 * @param route Identifier returned by SimulatedRouteCreate.
 * @returns True if a simulated route is loaded, otherwise false.
 */
declare function SimulatedRouteIsLoaded(route: number): boolean;
/**
 * Advances radio playback.
 */
declare function SkipRadioForward(): void;
/**
 * Advances the specified conversation to its next line.
 * @param conversation The conversation, by its name or its number in the game data.
 */
declare function SkipToNextScriptedConversationLine(conversation: Hash): void;
/**
 * Breaks a window of the vehicle.
 * @param vehicle Vehicle to inspect or change.
 * @param windowIndex The window, by its number: numbers.md has them, for example 0 (the windscreen).
 */
declare function SmashVehicleWindow(vehicle: Vehicle, windowIndex: number): void;
/**
 * Cancels the current spawn-point search.
 */
declare function SpawnpointsCancelSearch(): void;
/**
 * Returns the number of results from the spawn-point search.
 * @returns The number of results from the spawn-point search.
 */
declare function SpawnpointsGetNumSearchResults(): number;
/**
 * Reads a spawn search result into three separate coordinates.
 * @param resultIndex Index of the spawn-point result to read.
 * @returns outX (number) - X coordinate. ; outY (number) - Y coordinate. ; outZ (number) - Z coordinate.
 */
declare function SpawnpointsGetSearchResult(resultIndex: number): [number, number, number];
/**
 * Checks whether a spawn-point search is active.
 * @returns true if a spawn-point search is active, otherwise false.
 */
declare function SpawnpointsIsSearchActive(): boolean;
/**
 * Checks whether the spawn-point search is complete.
 * @returns true if the spawn-point search is complete, otherwise false.
 */
declare function SpawnpointsIsSearchComplete(): boolean;
/**
 * Checks whether the spawn-point search has failed.
 * @returns true if the spawn-point search has failed, otherwise false.
 */
declare function SpawnpointsIsSearchFailed(): boolean;
/**
 * Starts a spawn-point search around a position.
 * @param position World coordinates of the point, in metres.
 * @param width Width of the search area, in metres.
 * @param searchExtent Additional search extent parameter. Its interpretation and accepted range are not confirmed yet.
 * @param searchFlags Additional search flags parameter. Its interpretation and accepted range are not confirmed yet.
 * @param searchScale Additional search scale parameter. Its interpretation and accepted range are not confirmed yet.
 * @param durationMs Duration in milliseconds.
 * @param searchValueA Additional search value a parameter. Its interpretation and accepted range are not confirmed yet. Seen in the game: 0.
 * @param searchValueB Additional search value b parameter. Its interpretation and accepted range are not confirmed yet. Seen in the game: 0.
 */
declare function SpawnpointsStartSearch(position: Place, width: number, searchExtent: number, searchFlags: number, searchScale: number, durationMs: number, searchValueA: number, searchValueB: number): void;
/**
 * Requests activation of the selected special ability.
 * @param playerPed World ped controlled by the player. Use PlayerPedId().
 * @param abilitySlot Index of a special-ability slot on the player ped. Only use a known slot.
 */
declare function SpecialAbilitySetActivate(playerPed: Ped, abilitySlot: number): void;
/**
 * Sets the disabled state of a special-ability slot on the player ped.
 * @param playerPed World ped controlled by the player. Use PlayerPedId().
 * @param abilitySlot Special-ability slot on the player ped. Slots 0 and 1 occur. Other slots require validation. Seen in the game: 0, 1.
 * @param disabled true disables the selected feature. false releases that disable state. Seen in the game: true.
 */
declare function SpecialAbilitySetDisabled(playerPed: Ped, abilitySlot: number, disabled?: boolean): void;
/**
 * Starts an audio scene: its mix applies with its fade.
 * @param sceneIndex Index returned by RequestAudioScene.
 */
declare function StartAudioScene(sceneIndex: number): void;
/**
 * Requests an audio scene start with an entity. If the entity cannot be found, the scene starts normally.
 * @param sceneIndex Reserved audio scene index, from 0 to 15.
 * @param entity Handle of the entity to link to the scene.
 */
declare function StartAudioSceneWithEntity(sceneIndex: number, entity: Entity): void;
/**
 * Starts a fire attached to a world entity.
 * @param entity Existing world entity whose fire state is being inspected or changed.
 * @param fireScale Not a duration: 1.0 and 3.0 give the same fire. Its role is not known.
 * @param boneIndex Likely bone index. Only zero has been observed and the role is not confirmed yet.
 * @param fireFlags Fire behaviour mask. Zero sets no optional bits. The individual gameplay effects are not confirmed yet.
 */
declare function StartEntityFire(entity: Entity, fireScale: number, boneIndex: number, fireFlags: number): void;
/**
 * Casts a ray between two points and has its result at once: GetShapeTestResult answers in the same frame.
 * @param startPoint World coordinates of the start of the segment, in metres.
 * @param endPoint World coordinates of the end of the segment, in metres.
 * @param traceFlags Adds up what can be hit: 1 the world, 2 vehicles, 4 people by their outline, 8 people by their body, 16 objects, 256 probably plants
 * @param ignoreEntity Entity excluded from the query, or 0 for no exclusion.
 * @param optionFlags What it goes through. 4: nothing, all that is solid stops it
 * @returns A handle for the synchronous line-of-sight probe.
 */
declare function StartExpensiveSynchronousShapeTestLosProbe(startPoint: Place, endPoint: Place, traceFlags: number, ignoreEntity: Entity, optionFlags?: number): number;
/**
 * Opens an iterator over resource keys beginning with a prefix.
 * @param prefix Prefix for the keys to enumerate. An empty string matches every key.
 * @returns Iterator handle for FindKvp and EndFindKvp.
 */
declare function StartFindKvp(prefix: string): number;
/**
 * Starts a new GPS line that follows your own points exactly, with no point yet. Nothing shows until SetGpsCustomRouteRender.
 * @param color A colour of the game's display, by its name or its hash: COLOR_RED, COLOR_OBJECTIVE (by default)...
 * @returns Nothing.
 */
declare function StartGpsCustomRoute(color?: Hash): void;
/**
 * Starts a new GPS route made of your own points, with no point yet. Nothing shows until SetGpsMultiRouteRender.
 * @param color A colour of the game's display, by its name or its hash: COLOR_RED, COLOR_OBJECTIVE (by default)...
 * @returns Nothing.
 */
declare function StartGpsMultiRoute(color?: Hash): void;
/**
 * Takes the game's race HUD (timers, position, banner) for the script. Call it once before the SetModularHud functions; false: another user has it, do nothing else.
 * @returns true if the HUD is now the script's.
 */
declare function StartModularHudScript(): boolean;
/**
 * Starts an effect that lasts at a place, until it is stopped.
 * @param effectHash Effect hash. Select its asset with UseParticleFxAsset before each call.
 * @param position Fixed world position with no entity attachment.
 * @param rotation Angles around the three axes, apparently in degrees.
 * @param scale Its size, 1.0 for the normal size, from 0 to 50.
 * @param axisX true flips the effect on X
 * @param axisY true flips the effect on Y.
 * @param axisZ true flips the effect on Z.
 * @param option Zero lets the game choose a variation seed. A nonzero integer appears to set the seed.
 * @returns Keep the handle to change or stop the effect. Zero means failure.
 */
declare function StartParticleFxLoopedAtCoord(effectHash: Hash, position: Place, rotation: Place, scale: number, axisX: boolean, axisY: boolean, axisZ: boolean, option?: number): number;
/**
 * Starts a particle effect anchored to an entity bone. The returned handle can be used to adjust the running effect.
 * @param effectKey Key identifying the particle effect definition.
 * @param entity Entity whose component or state is accessed.
 * @param boneIndex Attachment bone index on the entity.
 * @param offset Displacement in the attachment frame.
 * @param rotation Rotation components. Angular convention not known yet.
 * @param scale Scale factor.
 * @param axisX First axis option. Its precise transform is not known yet.
 * @param axisY Second axis option. Its precise transform is not known yet.
 * @param axisZ Third axis option. Its precise transform is not known yet.
 * @param option 32-bit integer. Which values are valid is not known yet.
 * @returns A value of type integer.
 */
declare function StartParticleFxLoopedOnEntityBoneWithOptions(effectKey: Hash, entity: Entity, boneIndex: number, offset: Place, rotation: Place, scale: number, axisX: boolean, axisY: boolean, axisZ: boolean, option?: number): number;
/**
 * Starts an entity-attached particle effect with a local offset, rotation and scale.
 * @param effectKey Key identifying the particle effect definition.
 * @param entity Entity whose component or state is accessed.
 * @param offset Displacement in the attachment frame.
 * @param rotation Rotation components. Angular convention not known yet.
 * @param scale Scale factor.
 * @param axisX First axis option. Its precise transform is not known yet.
 * @param axisY Second axis option. Its precise transform is not known yet.
 * @param axisZ Third axis option. Its precise transform is not known yet.
 * @param option 32-bit integer. Which values are valid is not known yet.
 * @returns A value of type integer.
 */
declare function StartParticleFxLoopedOnEntityWithOptions(effectKey: Hash, entity: Entity, offset: Place, rotation: Place, scale: number, axisX: boolean, axisY: boolean, axisZ: boolean, option?: number): number;
/**
 * Plays an effect once at a place: an impact, a burst of sparks, a splash.
 * @param effectHash The effect, by its name or its hash. Select its file with UseParticleFxAsset before each call.
 * @param position The place in the world.
 * @param rotation Angles around the three axes, in degrees.
 * @param scale Its size, 1.0 for the normal size.
 * @param axisX true flips the effect on X
 * @param axisY true flips the effect on Y.
 * @param axisZ true flips the effect on Z.
 * @param option Leave it at 0.
 * @returns No return value: an effect that plays once cannot be stopped or changed.
 */
declare function StartParticleFxNonLoopedAtCoord(effectHash: Hash, position: Place, rotation: Place, scale: number, axisX: boolean, axisY: boolean, axisZ: boolean, option?: number): void;
/**
 * Plays an effect once on a bone of a character, a vehicle or an object: an impact, a burst of sparks, a splash.
 * @param effectHash The effect, by its name or its hash. Select its file with UseParticleFxAsset before each call.
 * @param entity The character, vehicle or object that carries the effect.
 * @param boneIndex The index of the bone, from GetPedBoneIndex or GetEntityBoneIndexByName.
 * @param offset How far from it, in metres.
 * @param rotation Angles around the three axes, in degrees.
 * @param scale Its size, 1.0 for the normal size.
 * @param axisX true flips the effect on X
 * @param axisY true flips the effect on Y.
 * @param axisZ true flips the effect on Z.
 * @param option Leave it at 0.
 * @returns No return value: an effect that plays once cannot be stopped or changed.
 */
declare function StartParticleFxNonLoopedOnEntityBoneWithOptions(effectHash: Hash, entity: Entity, boneIndex: number, offset: Place, rotation: Place, scale: number, axisX: boolean, axisY: boolean, axisZ: boolean, option?: number): void;
/**
 * Plays an effect once on a character, a vehicle or an object: an impact, a burst of sparks, a splash.
 * @param effectHash The effect, by its name or its hash. Select its file with UseParticleFxAsset before each call.
 * @param entity The character, vehicle or object that carries the effect.
 * @param offset How far from it, in metres.
 * @param rotation Angles around the three axes, in degrees.
 * @param scale Its size, 1.0 for the normal size.
 * @param axisX true flips the effect on X
 * @param axisY true flips the effect on Y.
 * @param axisZ true flips the effect on Z.
 * @param option Leave it at 0.
 * @returns No return value: an effect that plays once cannot be stopped or changed.
 */
declare function StartParticleFxNonLoopedOnEntityWithOptions(effectHash: Hash, entity: Entity, offset: Place, rotation: Place, scale: number, axisX: boolean, axisY: boolean, axisZ: boolean, option?: number): void;
/**
 * Begins a sequence of petrol trail decals.
 * @param trailType What is spilled, by its name or its hash: 'petrol', 'petrol_can', 'oil', 'water', 'blood', 'mud', 'paint', 'beer', 'moonshine', 'snow', 'sand', 'sugar', 'grain', 'flour', 'gunpowder', 'acid', 'puddle', and seven more whose name is not known (values.md). Any other value starts nothing.
 * @param width One number kept for the whole trail
 */
declare function StartPetrolTrailDecals(trailType: Hash, width: number): void;
/**
 * Starts a player teleport to the destination and heading.
 * @param player Local player index returned by GetPlayerIndex().
 * @param position World coordinates of the point, in metres.
 * @param heading Destination heading in degrees, normalised over one full turn (360).
 * @param teleportOptionA Additional teleport a switch. What each state does is not known yet.
 * @param teleportOptionB Additional teleport b switch. What each state does is not known yet.
 * @param teleportOptionC Additional teleport c switch. What each state does is not known yet.
 * @param teleportOptionD Additional teleport d switch. What each state does is not known yet.
 * @param teleportOptionE Additional teleport e switch. What each state does is not known yet.
 */
declare function StartPlayerTeleport(player: number, position: Place, heading: number, teleportOptionA?: boolean, teleportOptionB?: boolean, teleportOptionC?: boolean, teleportOptionD?: boolean, teleportOptionE?: boolean): void;
/**
 * Starts a decal trail with a fixed preset. Its material is not confirmed yet.
 * @param trailValue Float passed to trail creation, unit unknown.
 */
declare function StartPresetTrailDecals(trailValue: number): void;
/**
 * Starts a loaded conversation.
 * @param conversation The conversation, by its number in the game data.
 * @returns 1 to 4: accepted. 5: the conversation does not exist or is busy.
 */
declare function StartScriptConversation(conversation: Hash): number;
/**
 * Returns a handle for an oriented box collision test.
 * @param position World position in metres, ordered x, y, z.
 * @param dimensions Full size along the three box axes in metres. Use nonnegative lengths.
 * @param rotation Euler angles around the three axes, in degrees.
 * @param rotationOrder Euler rotation order, 0-5. Use the order used to produce the angles. Order 2 occurs with entity rotations. Seen in the game: 2, 0.
 * @param traceFlags Adds up what can be hit: 1 the world, 2 vehicles, 4 people by their outline, 8 people by their body, 16 objects, 256 probably plants
 * @param ignoreEntity Entity excluded from the query, or 0 for no exclusion.
 * @param optionFlags Additional collision query options. The low two bits select the mode (0-3). Higher bits are discarded. Seen in the game: 4.
 * @returns A handle for an oriented box collision test.
 */
declare function StartShapeTestBox(position: Place, dimensions: Place, rotation: Place, rotationOrder: number, traceFlags: number, ignoreEntity: Entity, optionFlags?: number): number;
/**
 * Returns a handle for a capsule collision test.
 * @param startPoint World coordinates of the start of the segment, in metres.
 * @param endPoint World coordinates of the end of the segment, in metres.
 * @param radius Nonnegative distance in metres.
 * @param traceFlags Adds up what can be hit: 1 the world, 2 vehicles, 4 people by their outline, 8 people by their body, 16 objects, 256 probably plants
 * @param ignoreEntity Entity excluded from the query, or 0 for no exclusion.
 * @param optionFlags What it goes through, by the values of StartExpensiveSynchronousShapeTestLosProbe: 4, nothing
 * @returns A handle for a capsule collision test.
 */
declare function StartShapeTestCapsule(startPoint: Place, endPoint: Place, radius: number, traceFlags: number, ignoreEntity: Entity, optionFlags?: number): number;
/**
 * Returns a handle for the line-of-sight shape test between the two points.
 * @param startPoint World coordinates of the start of the segment, in metres.
 * @param endPoint World coordinates of the end of the segment, in metres.
 * @param traceFlags Adds up what can be hit: 1 the world, 2 vehicles, 4 people by their outline, 8 people by their body, 16 objects, 256 probably plants
 * @param ignoreEntity Entity excluded from the query, or 0 for no exclusion.
 * @param optionFlags What it goes through. 4: nothing, all that is solid stops it
 * @returns A handle for the line-of-sight shape test between the two points.
 */
declare function StartShapeTestLosProbe(startPoint: Place, endPoint: Place, traceFlags: number, ignoreEntity: Entity, optionFlags?: number): number;
/**
 * Returns a handle for a sphere swept between the supplied points.
 * @param startPoint World coordinates of the start of the segment, in metres.
 * @param endPoint World coordinates of the end of the segment, in metres.
 * @param radius Nonnegative distance in metres. Seen in the game: 0.1.
 * @param traceFlags Adds up what can be hit: 1 the world, 2 vehicles, 4 people by their outline, 8 people by their body, 16 objects, 256 probably plants
 * @param ignoreEntity Entity excluded from the query, or 0 for no exclusion.
 * @param optionFlags What it goes through, by the values of StartExpensiveSynchronousShapeTestLosProbe: 4, nothing
 * @returns A handle for a sphere swept between the supplied points.
 */
declare function StartShapeTestSweptSphere(startPoint: Place, endPoint: Place, radius: number, traceFlags: number, ignoreEntity: Entity, optionFlags?: number): number;
/**
 * Tells whether a state has a key.
 * @param stateName The name of a state: 'player:3', 'entity:16777223' or 'global'.
 * @param key The key.
 * @returns true when the state has this key.
 */
declare function StateBagHasKey(stateName: string, key: string): boolean;
/**
 * Stops scripted conversations using three stop switches.
 * @param finishLine Candidate switch for waiting until the current line ends. Timing requires confirmation. Seen in the game: true, false.
 * @param stopOption2 Playback stop switch. What it does on its own is not known yet. Seen in the game: false.
 * @param stopOption3 Playback stop switch. What it does on its own is not known yet. Seen in the game: false.
 */
declare function StopAllScriptedConversations(finishLine: boolean, stopOption2?: boolean, stopOption3?: boolean): void;
/**
 * Stops animation playback on the ped.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param stopOption Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function StopAnimPlayback(ped: Ped, stopOption?: boolean): void;
/**
 * Stops a specific animation task for the ped.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param dictionaryHash 32-bit identifier of the animation dictionary.
 * @param animationHash 32-bit identifier of the animation clip.
 * @param blendOutSpeed Blend-out setting for stopping the clip. Its units are not confirmed yet. Seen in the game: 0.125.
 */
declare function StopAnimTask(ped: Ped, dictionaryHash: Hash, animationHash: Hash, blendOutSpeed: number): void;
/**
 * Stops an audio scene: the mix goes back with its fade. The reservations are kept.
 * @param sceneIndex Index returned by RequestAudioScene.
 */
declare function StopAudioScene(sceneIndex: number): void;
/**
 * Stops a movie of the game. Its number stays taken until ReleaseBinkMovie.
 * @param movie Number of the movie, from SetBinkMovie.
 */
declare function StopBinkMovie(movie: number): void;
/**
 * Cancels BringVehicleToHalt: the vehicle can move again.
 * @param vehicle Number of the vehicle.
 */
declare function StopBringingVehicleToHalt(vehicle: Vehicle): void;
/**
 * Stops a scripted camera from pointing at its target.
 * @param camera Live scripted camera handle obtained from camera creation.
 */
declare function StopCamPointing(camera: Cam): void;
/**
 * Stops shaking a scripted camera.
 * @param camera Live scripted camera handle obtained from camera creation.
 * @param immediate Requests an immediate stop when true and a wind-down when false.
 */
declare function StopCamShaking(camera: Cam, immediate: boolean): void;
/**
 * Stops cinematic camera shakes.
 * @param immediate True to stop immediately, false to let the shake fade.
 */
declare function StopCinematicCamShaking(immediate: boolean): void;
/**
 * Stops controller vibration for the selected input group.
 * @param controlGroup Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route. Seen in the game: 2.
 */
declare function StopControlShake(controlGroup: number): void;
/**
 * Interrupts the ped's current ambient speech.
 * @param ped Ped whose speech, audio or path state is used. Supply a live ped handle.
 * @param stopMode Speech interruption mode. The effect of other modes is not confirmed yet. Seen in the game: 0.
 */
declare function StopCurrentPlayingAmbientSpeech(ped: Ped, stopMode: number): void;
/**
 * Interrupts the speech currently playing on the specified ped.
 * @param ped Ped whose speech, audio or path state is used. Supply a live ped handle.
 * @param stopMode Speech interruption mode. The effect of other modes is not confirmed yet. Seen in the game: 0.
 */
declare function StopCurrentPlayingSpeech(ped: Ped, stopMode: number): void;
/**
 * Stops playback of the specified animation on the entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @param animDict First animation key, likely the dictionary.
 * @param clip Second animation key, likely the clip.
 * @param blendValue Nonnegative values request a blend setting before stopping. The time scale is not confirmed yet.
 */
declare function StopEntityAnim(entity: Entity, animDict: Hash, clip: Hash, blendValue: number): void;
/**
 * Puts out the fire on an entity. On a ped, it kills it.
 * @param entity Existing world entity whose fire state is being inspected or changed.
 * @param extinguishOption Changes the flags applied when extinguishing the entity. false is observed. The visible effect of true is not confirmed yet.
 * @param otherEntityOption Secondary extinguishing mode for non-character entities. Both values occur. Characters use their own extinguishing path.
 */
declare function StopEntityFire(entity: Entity, extinguishOption?: boolean, otherEntityOption?: boolean): void;
/**
 * Puts out the fires around a point. A burning ped there dies.
 * @param position World coordinates in metres, in x, y, z order.
 * @param radius Search distance from the centre in world metres. Use a nonnegative radius.
 */
declare function StopFireInRange(position: Place, radius: number): void;
/**
 * Stops shaking the gameplay camera.
 * @param immediate Requests an immediate stop when true and a wind-down when false.
 */
declare function StopGameplayCamShaking(immediate: boolean): void;
/**
 * Gives the race HUD back to the game. Hide what you showed first.
 */
declare function StopModularHudScript(): void;
/**
 * Stops an effect that lasts.
 * @param effect Number of the effect, as StartParticleFxLoopedAtCoord returns it.
 */
declare function StopParticleFxLooped(effect: number): void;
/**
 * Switches the ped's speech suppression on or off.
 * @param ped Ped whose speech, audio or path state is used. Supply a live ped handle.
 * @param disabled True applies the named audio suppression. False lifts it. Seen in the game: false, true.
 */
declare function StopPedSpeaking(ped: Ped, disabled: boolean): void;
/**
 * Stops the current player teleport.
 */
declare function StopPlayerTeleport(): void;
/**
 * Leaves a scripted camera: the camera of the game starts from its place and catches up.
 * @param catchUpOption Chooses between two ways back to the camera of the game
 * @param catchUpValue Setting of the transition, unit not confirmed
 * @param blendMode Kind of transition
 * @param finalOption Not confirmed
 */
declare function StopRenderingScriptCamsUsingCatchUp(catchUpOption: boolean, catchUpValue: number, blendMode: number, finalOption?: boolean): void;
/**
 * Requests a camera transition back to gameplay with catch-up. The last two options are passed separately and also control a shared switch.
 * @param enabled Switch passed to the operation.
 * @param amount Camera catch-up value, unit unknown.
 * @param blendMode Blend mode, observed value of thirty-one.
 * @param flags Option bits passed to the operation. Their complete mapping is not known yet.
 * @param option Selects an option of the operation. Signed 32-bit input. Which values are valid is not known yet.
 */
declare function StopRenderingScriptCamsWithCatchUpOptions(enabled: boolean, amount: number, blendMode: number, flags: number, option?: number): void;
/**
 * Stops global script camera shakes.
 * @param immediate True to stop immediately, false to let the shake fade.
 */
declare function StopScriptGlobalShaking(immediate: boolean): void;
/**
 * Stops a conversation.
 * @param conversation Conversation identifier. Zero and removed conversations are not found.
 * @param finishLine false stops at once
 * @param stopOption true cuts at the next marker of the playback
 * @returns The rank of the current line, 0 included; -1 when the conversation is not found.
 */
declare function StopScriptedConversation(conversation: Hash, finishLine?: boolean, stopOption?: boolean): number;
/**
 * Stops a scripted ambient speech line created by CreateNewScriptedPedAmbientSpeech.
 * @param speechId Number returned by CreateNewScriptedPedAmbientSpeech.
 */
declare function StopScriptedPedAmbientSpeech(speechId: number): void;
/**
 * Stops a sound. It does not release it.
 * @param soundId Index returned by CreateSound.
 * @param stopCommand 0, as the game's own clean-up does.
 */
declare function StopSound(soundId: number, stopCommand: number): void;
/**
 * Subtracts signed calendar and time components from a packed timestamp and writes the revised timestamp back.
 * @param timestamp Packed timestamp in seconds since 1970.
 * @param seconds Seconds to subtract.
 * @param minutes Minutes to subtract.
 * @param hours Hours to subtract.
 * @param days Days to subtract.
 * @param months Months to subtract.
 * @param years Years to subtract.
 * @returns timestamp (integer) - Updated timestamp.
 */
declare function SubtractFromGameTimestamp(timestamp: number, seconds: number, minutes: number, hours: number, days: number, months: number, years: number): number;
/**
 * Configures crime suppression for the player in the current frame.
 * @param playerPed Current player character, normally PlayerPedId().
 * @param crimeKey The crime, by its name or its hash: values.md has the 120 of them, for example "CRIME_DANGEROUS_DRIVING" or "CRIME_THEFT_VEHICLE". Many have a second name in _LAW: the same thing, done to the police.
 * @param maxCount Capacity of the suppression record: 8 at most, and at least minCount. The game also gives 0.
 * @param minCount Secondary suppression threshold at or below maxCount. Zero is attested.
 * @param suppressionOption Additional suppression setting stored with the record. -1 is attested. Examples include 0xFFFFFFFF.
 */
declare function SuppressCrimeThisFrame(playerPed: Ped, crimeKey: Hash, maxCount: number, minCount: number, suppressionOption?: number): void;
/**
 * Requests suppression of shocking events for the next frame.
 */
declare function SuppressShockingEventsNextFrame(): void;
/**
 * Tells the ped to turn to a specified heading.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param heading Target heading in the game's angular convention, in degrees.
 * @param timeoutMs Time allowed to complete the action, in milliseconds. Seen in the game: 0.
 */
declare function TaskAchieveHeading(ped: Ped, heading: number, timeoutMs: number): void;
/**
 * Assigns an alerted behaviour to an animal ped.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetEntity Entity used as the target or reference for the action.
 * @param durationMs Duration of the requested state or action, in milliseconds. Seen in the game: -1.
 */
declare function TaskAnimalAlerted(ped: Ped, targetEntity: Entity, durationMs: number): void;
/**
 * Assigns an unalerted behaviour to an animal ped.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param durationMs Duration of the requested state or action, in milliseconds. Seen in the game: -1.
 * @param behaviourId Code selecting an animal behaviour.
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param optionB Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskAnimalUnalerted(ped: Ped, durationMs: number | null, behaviourId: number, optionA?: boolean, optionB?: boolean): void;
/**
 * Tells the ped to arrest another character.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetPed Other character serving as the target.
 */
declare function TaskArrestPed(ped: Ped, targetPed: Ped): void;
/**
 * Directs an animal ped to bark at a target.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetEntity Entity used as the target or reference for the action.
 * @param modeSwitch Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskBark(ped: Ped, targetEntity: Entity, modeSwitch: boolean): void;
/**
 * Requests boarding. Zero uses the default selection. A nonzero value must match an entry identifier on the vehicle.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param timeoutMs Time allowed to complete the action, in milliseconds.
 * @param entryId The identifier of one of the entries of the vehicle
 * @param moveBlendRatio Unitless locomotion blend value used to choose or request a gait.
 * @param enterFlags Option bits for this operation. The effect of each bit is not confirmed yet.
 */
declare function TaskBoardVehicle(ped: Ped, vehicle: Vehicle, timeoutMs: number, entryId: number, moveBlendRatio: number, enterFlags: number): void;
/**
 * Assigns a boat mission to the driver.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param targetVehicle Other vehicle serving as the target.
 * @param targetPed Other character serving as the target.
 * @param destination World position to reach, in x, y, z order.
 * @param missionType Numeric selector for the vehicle mission. Seen in the game: 8, 26.
 * @param speed Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
 * @param drivingStyle 32-bit combination of driving behaviour flags. Individual bits are only partly understood. Seen in the game: 1064983.
 * @param radius Radius of the relevant area in metres. Seen in the game: 5, 15.
 * @param missionFlags Option bits for this operation. The effect of each bit is not confirmed yet. Seen in the game: 7.
 */
declare function TaskBoatMission(ped: Ped, vehicle: Vehicle, targetVehicle: Vehicle, targetPed: Ped, destination: Place, missionType: number, speed: number, drivingStyle: number, radius: number, missionFlags: number): void;
/**
 * Assigns an action involving a carriable entity.
 * @param carriable Entity to carry or release.
 * @param carryConfig Key for the carrying configuration.
 * @param carrier Ped carrying the entity.
 * @param slot Requested carry slot.
 * @param flags Carry options. Individual bits are only partly understood.
 */
declare function TaskCarriable(carriable: Entity, carryConfig: Hash, carrier: Entity, slot: number, flags: number): void;
/**
 * Clears the ped's assigned defensive area.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 */
declare function TaskClearDefensiveArea(ped: Ped): void;
/**
 * Clears the ped's scripted look target.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 */
declare function TaskClearLookAt(ped: Ped): void;
/**
 * Assigns a climbing task to the ped.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 */
declare function TaskClimb(ped: Ped): void;
/**
 * Makes an animal charge another ped, and not leave it alone afterwards.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetPed Other character serving as the target.
 */
declare function TaskCombatAnimalChargePed(ped: Ped, targetPed: Ped): void;
/**
 * Directs an animal to warn another ped.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetPed Other character serving as the target.
 * @param mode Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 */
declare function TaskCombatAnimalWarn(ped: Ped, targetPed: Ped, mode: number): void;
/**
 * Assigns the ped a combat task against another ped.
 * @param ped Ped assigned to combat. Zero can add the task to an open sequence.
 * @param targetPed The target must be an existing ped.
 * @param combatFlags A mask: the task keeps bits 0 to 27 and ignores the others. What each bit does is still unknown: leave 0, the base setting.
 * @param secondaryFlags A mask that guides the choice of the combat mode. Partly understood: 1 suggests a fallback mode
 */
declare function TaskCombatPed(ped: Ped, targetPed: Ped, combatFlags?: number, secondaryFlags?: number): void;
/**
 * Tells the ped to cower.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param durationMs Duration of the requested state or action, in milliseconds. Seen in the game: -1.
 * @param targetEntity Entity used as the target or reference for the action.
 * @param mode Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 */
declare function TaskCower(ped: Ped, durationMs: number, targetEntity: Entity, mode: number): void;
/**
 * Requests disembarking. Zero selects the default entry. A nonzero value identifies a vehicle entry. A null vehicle reference allows the current vehicle to be used.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param timeoutMs Time allowed to complete the action, in milliseconds.
 * @param entryId The identifier of one of the entries of the vehicle
 * @param moveBlendRatio Unitless locomotion blend value used to choose or request a gait.
 * @param exitFlags Option bits for this operation. The effect of each bit is not confirmed yet.
 */
declare function TaskDisembarkVehicle(ped: Ped, vehicle: Vehicle, timeoutMs: number, entryId: number, moveBlendRatio: number, exitFlags: number): void;
/**
 * Requests fire from a vehicle. Accuracy must be an integer from 0 to 100. Supply at most one target ped or vehicle. With neither, the given point is used.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetPed Other character serving as the target.
 * @param targetVehicle Other vehicle serving as the target.
 * @param aimPosition World position used for aiming.
 * @param distance Distance requested by the operation, in metres.
 * @param accuracy Shooting accuracy setting. Its numeric scale is not confirmed yet.
 * @param firingOption Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param firingPattern 32-bit firing pattern identifier.
 */
declare function TaskDriveBy(ped: Ped, targetPed: Ped, targetVehicle: Vehicle, aimPosition: Place, distance: number, accuracy: number, firingOption: boolean, firingPattern: Hash): void;
/**
 * Asks the ped to duck. Use 1 to 65,535 ms or -1 for a zero deadline. Longer positive durations are truncated to 16 bits.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param durationMs Duration of the requested state or action, in milliseconds.
 */
declare function TaskDuck(ped: Ped, durationMs: number): void;
/**
 * Tells the ped to enter the vehicle at the requested seat.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param timeoutMs Time allowed to complete the action, in milliseconds. Seen in the game: -1, 20000.
 * @param seatIndex Seat relative to the driver. -1 selects the driver and 0 the first passenger. Available seats depend on the model.
 * @param moveBlendRatio Unitless locomotion blend value used to choose or request a gait. Seen in the game: 1.5.
 * @param enterFlags How to get in: add the numbers of numbers.md together. 1 resumes an interrupted entry. 4 pulls the occupant out whatever their relationship to the ped (seen in game: without it, the ped waits at the door).
 */
declare function TaskEnterVehicle(ped: Ped, vehicle: Vehicle, timeoutMs: number, seatIndex: number, moveBlendRatio: number, enterFlags: number): void;
/**
 * Assigns an evasive animation relative to an entity.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetEntity Entity used as the target or reference for the action.
 * @param mode Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 */
declare function TaskEvasiveAnim(ped: Ped, targetEntity: Entity, mode: number): void;
/**
 * Tells all occupants to leave the vehicle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param exitOption Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskEveryoneLeaveVehicle(vehicle: Vehicle, exitOption?: boolean): void;
/**
 * Makes the ped flee from a world position.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param position World position in x, y, z order.
 * @param fleeMode Selector for the flee behaviour. Mode meanings are not confirmed yet. Seen in the game: 7, 1, 5, 8.
 * @param fleeFlags 64-bit mask defining options for the flee task. Zero leaves all these bits clear. Seen in the game: 0, 65792.
 */
declare function TaskFleeCoord(ped: Ped, position: Place, fleeMode: number, fleeFlags: number | string): void;
/**
 * Directs the ped to flee a position via a second point.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param position World position in x, y, z order.
 * @param viaPosition Intermediate world position on the escape route.
 * @param fleeMode Selector for the flee behaviour. Mode meanings are not confirmed yet. Seen in the game: 0, 17.
 * @param fleeFlags 64-bit mask defining options for the flee task. Zero leaves all these bits clear. Seen in the game: 0.
 */
declare function TaskFleeCoordVia(ped: Ped, position: Place, viaPosition: Place, fleeMode: number, fleeFlags?: number | string): void;
/**
 * Makes the ped flee from another ped.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetPed Other character serving as the target.
 * @param fleeMode Selector for the flee behaviour. Mode meanings are not confirmed yet. Common observed values include 8, 5, 0, 1, 17, 2, 4, 13.
 * @param fleeFlags 64-bit mask defining options for the flee task. Zero leaves all these bits clear. Seen in the game: 0, 1114640, 8448, 16640, 2097408.
 */
declare function TaskFleePed(ped: Ped, targetPed: Ped, fleeMode: number, fleeFlags: number | string): void;
/**
 * Directs the ped to flee another ped via an intermediate point.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetPed Other character serving as the target.
 * @param viaPosition Intermediate world position on the escape route.
 * @param fleeMode Selector for the flee behaviour. Mode meanings are not confirmed yet.
 * @param fleeFlags 64-bit mask defining options for the flee task. Zero leaves all these bits clear.
 */
declare function TaskFleePedVia(ped: Ped, targetPed: Ped, viaPosition: Place, fleeMode: number, fleeFlags: number | string): void;
/**
 * Tells a flying ped to fly away from an entity.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetEntity Entity used as the target or reference for the action.
 */
declare function TaskFlyAway(ped: Ped, targetEntity: Entity): void;
/**
 * Directs a flying ped towards a position.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param speed Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
 * @param destination World position to reach, in x, y, z order.
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param modeSwitch Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskFlyToCoord(ped: Ped, speed: number, destination: Place, optionA: boolean, modeSwitch: boolean): void;
/**
 * Assigns a circling flight task.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param speed Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command. Seen in the game: 0.5, 0.25.
 * @param center Likely center of the circle. The three coordinates are checked separately.
 * @param orbitSetting Orbit setting. Zero and -1 were observed. Its role as a radius is not confirmed yet.
 * @param flightTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet.
 */
declare function TaskFlyingCircle(ped: Ped, speed: number, center: Place, orbitSetting: number, flightTuning: number): void;
/**
 * Follows one entity while aiming at another.
 * @param ped Current ped handle.
 * @param follow Entity to follow.
 * @param aimAt Entity to aim at.
 * @param shoot Likely allows firing while aiming. Check with a dummy.
 * @param duration Positive duration or -1 for special handling. Unit not confirmed yet.
 * @param targetRadius Requested distance from the target.
 * @param moveBlendRatio Requested movement blend ratio.
 * @param flags Movement flags. Start with zero.
 */
declare function TaskFollowEntityWhileAimingAtEntity(ped: Ped, follow: Entity, aimAt: Entity, shoot: boolean, duration: number, targetRadius: number, moveBlendRatio: number, flags: number): void;
/**
 * Tells the ped to follow an entity at a relative offset.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetEntity Entity used as the target or reference for the action.
 * @param offset Offset relative to the reference entity along its axes.
 * @param moveBlendRatio Unitless locomotion blend value used to choose or request a gait.
 * @param timeoutMs Time allowed to complete the action, in milliseconds.
 * @param stopDistance Distance from the destination at which to stop.
 * @param modeSwitch Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param followOption Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskFollowToOffsetOfEntity(ped: Ped, targetEntity: Entity, offset: Place, moveBlendRatio: number, timeoutMs: number, stopDistance: number, modeSwitch: boolean, followOption?: boolean): void;
/**
 * Requests fire at an entity while aiming. Duration is in milliseconds. Use -1 for no deadline. The fourth argument identifies a firing pattern.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetEntity Entity used as the target or reference for the action.
 * @param durationMs Duration in milliseconds
 * @param firingPattern The hash of a firing pattern
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskForceFireAtEntityWhileAiming(ped: Ped, targetEntity: Entity, durationMs: number, firingPattern: Hash, optionA?: boolean): void;
/**
 * Requests a motion state for the ped.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param stateHash 32-bit identifier of the desired motion state.
 * @param force Forces the requested state. Accepts true or false.
 */
declare function TaskForceMotionState(ped: Ped, stateHash: Hash, force: boolean): void;
/**
 * Directs the ped to travel straight towards a destination described by a movement record.
 * @param ped Character receiving the order.
 * @param movementData Where to go, and how. Its fields are below. Bytes made with string.pack still work.
 */
declare function TaskGoStraightToCoord(ped: Ped, movementData: { /** Where to go. */ position: Place; /** 1.0 walks, 2.0 runs, 3.0 sprints. */ speed?: number; /** Gives up after that many milliseconds; -1: never. */ timeout?: number; /** How close is close enough. */ distance?: number; /** Where to look once there, in degrees; without it, as it comes. */ heading?: number; }): void;
/**
 * Moves the ped straight to an offset from an entity. Only the low bit of the last integer is used.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetEntity Entity used as the target or reference for the action.
 * @param offset Offset relative to the reference entity along its axes.
 * @param speed Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
 * @param timeoutMs Time allowed to complete the action, in milliseconds.
 * @param optionBit Only its first bit counts.
 */
declare function TaskGoStraightToCoordRelativeToEntity(ped: Ped, targetEntity: Entity, offset: Place, speed: number, timeoutMs: number, optionBit?: number): void;
/**
 * Moves the ped to a destination while aiming at hostile entities near a second point.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param destination World position to reach, in x, y, z order.
 * @param aimPosition World position used for aiming.
 * @param moveBlendRatio Unitless locomotion blend value used to choose or request a gait.
 * @param radius Radius of the relevant area in metres.
 * @param mode Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 * @param aimFlags Option bits for this operation. The effect of each bit is not confirmed yet.
 * @param optionA Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 */
declare function TaskGoToCoordAndAimAtHatedEntitiesNearCoord(ped: Ped, destination: Place, aimPosition: Place, moveBlendRatio: number, radius: number, mode: number, aimFlags: number, optionA?: number): void;
/**
 * Sends a ped to a place, on foot or by car: the game chooses.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param destination World position to reach, in x, y, z order.
 * @param moveBlendRatio How fast on foot: 1.0 walks, 3.0 runs.
 * @param vehicle The car to take. 0: the ped picks one itself, if it finds any.
 * @param drivingStyle 32-bit combination of driving behaviour flags. Individual bits are only partly understood. Seen in the game: 1065091.
 * @param range Range setting for this task. Special negative values may be task-specific. Seen in the game: -1.
 */
declare function TaskGoToCoordAnyMeans(ped: Ped, destination: Place, moveBlendRatio: number, vehicle: Vehicle, drivingStyle?: number, range?: number): void;
/**
 * Assigns travel by available means with extra route settings.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param destination World position to reach, in x, y, z order.
 * @param moveBlendRatio Unitless locomotion blend value used to choose or request a gait.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param drivingStyle 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
 * @param range Range setting for this task. Special negative values may be task-specific.
 * @param approachDistance Distance setting for the final approach. Its switching condition is not confirmed yet.
 * @param routeTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet.
 * @param mode Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 * @param extraTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet.
 */
declare function TaskGoToCoordAnyMeansExtraParams(ped: Ped, destination: Place, moveBlendRatio: number, vehicle: Vehicle, drivingStyle: number, range: number, approachDistance: number, routeTuning: number, mode: number, extraTuning: number): void;
/**
 * Moves the ped towards one position while aiming at another.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param destination World position to reach, in x, y, z order.
 * @param aimPosition World position used for aiming.
 * @param moveBlendRatio Unitless locomotion blend value used to choose or request a gait.
 * @param stopDistance Distance from the destination at which to stop.
 * @param mode Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 * @param aimFlags Option bits for this operation. The effect of each bit is not confirmed yet.
 * @param optionA Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 * @param destinationEntity Reference for a relative destination. Zero keeps the destination in world coordinates.
 */
declare function TaskGoToCoordWhileAimingAtCoord(ped: Ped, destination: Place, aimPosition: Place, moveBlendRatio: number, stopDistance: number, mode: number, aimFlags: number, optionA: number, destinationEntity: Entity): void;
/**
 * Moves to a point while aiming at a moving entity.
 * @param ped Current ped handle.
 * @param destination Point to reach, relative to the destination entity when supplied.
 * @param aimAt Entity to aim at.
 * @param moveBlendRatio Requested movement blend ratio.
 * @param stopDistance Requested stopping distance.
 * @param mode Task mode. Use a known valid value.
 * @param aimFlags Aiming flags. The mask 64 is tested.
 * @param aimOption Integer aiming option. Exact effect unknown.
 * @param destinationEntity Reference entity for the destination, or zero for world coordinates.
 */
declare function TaskGoToCoordWhileAimingAtEntity(ped: Ped, destination: Place, aimAt: Entity, moveBlendRatio: number, stopDistance: number, mode: number, aimFlags: number, aimOption: number, destinationEntity: Entity): void;
/**
 * Moves the ped towards an entity until it reaches the stopping distance or the time runs out.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetEntity Entity used as the target or reference for the action.
 * @param durationMs Duration of the requested state or action, in milliseconds. Seen in the game: 20000, -1, 8000, 4000.
 * @param stopDistance Distance from the destination at which to stop. Seen in the game: 0.5, 3, 0, 4, 0.2, 1.0.
 * @param moveBlendRatio Unitless locomotion blend value used to choose or request a gait. Seen in the game: 0.25, 1.0, 1.5, 1.02.
 */
declare function TaskGoToEntity(ped: Ped, targetEntity: Entity, durationMs: number, stopDistance: number, moveBlendRatio: number): void;
/**
 * Moves the ped towards an entity while aiming at a point.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetEntity Entity used as the target or reference for the action.
 * @param aimPosition World position used for aiming.
 * @param moveBlendRatio Unitless locomotion blend value used to choose or request a gait.
 * @param stopDistance Distance from the destination at which to stop.
 * @param mode Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 * @param aimFlags Option bits for this operation. The effect of each bit is not confirmed yet.
 * @param optionA Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 */
declare function TaskGoToEntityWhileAimingAtCoord(ped: Ped, targetEntity: Entity, aimPosition: Place, moveBlendRatio: number, stopDistance: number, mode: number, aimFlags: number, optionA?: number): void;
/**
 * Approaches one entity while aiming at another.
 * @param ped Current ped handle.
 * @param target Live target entity.
 * @param aimAt Entity to aim at.
 * @param moveBlendRatio Requested movement blend ratio.
 * @param stopDistance Requested stopping distance.
 * @param mode Task mode. Use a known valid value.
 * @param aimFlags Aiming flags. The mask 64 is tested.
 * @param aimOption Integer aiming option. Exact effect unknown.
 */
declare function TaskGoToEntityWhileAimingAtEntity(ped: Ped, target: Entity, aimAt: Entity, moveBlendRatio: number, stopDistance: number, mode: number, aimFlags: number, aimOption?: number): void;
/**
 * Moves to a position defined by a distance and angle around an entity.
 * @param ped Current ped handle.
 * @param target Live target entity.
 * @param duration Positive duration or -1 for special handling. Unit not confirmed yet.
 * @param targetRadius Requested distance from the target.
 * @param angle Angle in degrees from -180 to 180.
 * @param moveBlendRatio Requested movement blend ratio.
 * @param flags Movement flags. Start with zero.
 */
declare function TaskGotoEntityOffset(ped: Ped, target: Entity, duration: number, targetRadius: number, angle: number, moveBlendRatio: number, flags: number): void;
/**
 * Moves the ped to a point offset horizontally from the target.
 * @param ped Ped moving towards the target.
 * @param targetEntity Entity used as the offset origin.
 * @param durationMs Requested duration, likely in milliseconds.
 * @param targetRadius Arrival radius around the target point.
 * @param offsetX Offset on the first horizontal axis.
 * @param offsetY Offset on the second horizontal axis.
 * @param moveBlendRatio Movement blend ratio. A value of 1 was observed.
 * @param flags Relative movement options. The individual bits are not confirmed yet.
 */
declare function TaskGotoEntityOffsetXy(ped: Ped, targetEntity: Entity, durationMs: number, targetRadius: number, offsetX: number, offsetY: number, moveBlendRatio: number | null, flags: number): void;
/**
 * Moves to a horizontal offset while aiming at the target.
 * @param ped Current ped handle.
 * @param target Live target entity.
 * @param shoot Likely allows firing while aiming. Check with a dummy.
 * @param duration Positive duration or -1 for special handling. Unit not confirmed yet.
 * @param targetRadius Requested distance from the target.
 * @param offsetX Local X offset.
 * @param offsetY Local Y offset.
 * @param moveBlendRatio Requested movement blend ratio.
 * @param flags Movement flags. Start with zero.
 */
declare function TaskGotoEntityOffsetXyAiming(ped: Ped, target: Entity, shoot: boolean, duration: number, targetRadius: number, offsetX: number, offsetY: number, moveBlendRatio: number, flags: number): void;
/**
 * A ped grabs another one, with the game's own hold. Grabbed, the player gets free by hammering X, on the keyboard as on the gamepad.
 * @param grappleData Who grabs whom. Its fields are below.
 * @returns The integer 1, even when nothing starts: read GetPedGrappleState instead.
 */
declare function TaskGrapple(grappleData: { /** The ped who grabs. */ ped: Entity; /** The ped to grab. It can be the player. */ target: Entity; }): number;
/**
 * Assigns the ped to guard a designated defensive area.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param position World position in x, y, z order.
 * @param radius Radius of the relevant area in metres. Seen in the game: 0.
 * @param guardTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet. Seen in the game: 0, 5.
 * @param durationMs Duration of the requested state or action, in milliseconds. Seen in the game: -1.
 */
declare function TaskGuardAssignedDefensiveArea(ped: Ped, position: Place, radius: number, guardTuning: number, durationMs?: number): void;
/**
 * Assigns the ped to guard its current position.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param radius Radius of the relevant area in metres. Seen in the game: 0.
 * @param guardTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet. Seen in the game: 3.
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskGuardCurrentPosition(ped: Ped, radius?: number, guardTuning?: number, optionA?: boolean): void;
/**
 * Assigns a ped to guard a volume from a position with a given heading.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param volumeId Handle of the volume to guard.
 * @param position Guard position in world coordinates.
 * @param heading Guard heading normalized by the engine.
 * @param patrolProximity Likely patrol distance around the guard post.
 * @param durationMs Positive duration in milliseconds or -1 for no time limit.
 */
declare function TaskGuardDefensiveArea(ped: Ped, volumeId: number, position: Place, heading: number, patrolProximity?: number, durationMs?: number): void;
/**
 * Asks the ped to raise their hands. At creation, values over 20,000 ms and -1 become 20,000 ms. Other nonpositive values are rejected.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param durationMs Duration of the requested state or action, in milliseconds.
 * @param targetPed Other character serving as the target.
 * @param mode Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 * @param optionA Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 */
declare function TaskHandsUp(ped: Ped, durationMs: number, targetPed: Ped, mode: number, optionA?: number): void;
/**
 * Assigns a helicopter pursuit relative to a target.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetEntity Entity used as the target or reference for the action.
 * @param offset Offset relative to the reference entity along its axes.
 */
declare function TaskHeliChase(ped: Ped, targetEntity: Entity, offset: Place): void;
/**
 * Requests an intimidation response involving another ped.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetPed Other character serving as the target.
 * @param mode Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param optionB Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param optionC Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param optionD Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param optionE Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @returns true when the operation reports success, otherwise false.
 */
declare function TaskIntimidated2(ped: Ped, targetPed: Ped, mode: number, optionA?: boolean, optionB?: boolean, optionC?: boolean, optionD?: boolean, optionE?: boolean): boolean;
/**
 * Directs the ped to investigate the specified target.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param position World position in x, y, z order.
 * @param investigationFlags Option bits for this operation. The effect of each bit is not confirmed yet. Seen in the game: 72.
 */
declare function TaskInvestigate(ped: Ped, position: Place, investigationFlags: number): void;
/**
 * A character takes a real object of the game in the hand and uses it: drinks a can, bites a taco, smokes a cigar, looks at a phone, throws banknotes, reads a book.
 * @param ped The character: the player, or anyone else.
 * @param interaction What they hold, and what they do with it. Its fields are below. Bytes made with string.pack still work.
 * @returns true when the game takes the order; the object comes to the hand half a second later. It does not say that the hand holds something: ask GetItemInteractionEntityFromPed then. false: the game does not know this movement.
 */
declare function TaskItemInteraction(ped: Ped, interaction: { /** The movement to start with (item-moves.md). Without it, give select. */ move?: Hash; /** The item of the game it stands for, when it has one. */ item?: Hash; /** Lets the game choose the movement for this kind of use; it goes before move. */ select?: Hash; /** Which of the objects of the ped it takes; 0: the first. */ slot?: Hash; /** The object in the hand; without it, the one of the movement. */ model?: number; /** The second object, for a movement that has two. */ secondModel?: number; /** Seconds to come into the movement; -1: the game chooses. */ blendIn?: number; /** Seconds before it stops on its own; -1: never. */ duration?: number; /** 0: the game chooses; 1: the right hand; 2: the left one. When it has no such movement for that hand, it keeps the one it has, without a word. */ hand?: number; /** An object that exists already, to take in the hand. */ object?: Entity; }): boolean;
/**
 * Tells the ped to jump.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 */
declare function TaskJump(ped: Ped): void;
/**
 * Assigns an alternative jump task with a target.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param destination Likely jump position, separate from the target reference.
 * @param targetEntity Entity used as the target or reference for the action.
 */
declare function TaskJump2(ped: Ped, destination: Place, targetEntity: Entity): void;
/**
 * Knocks the ped out: it falls and lies there, alive, and the player's keys no longer move it.
 * @param ped Character receiving the order.
 * @param durationMs How long, in milliseconds
 * @param optionA Effect unknown. false in our tests.
 */
declare function TaskKnockedOut(ped: Ped, durationMs: number, optionA?: boolean): void;
/**
 * Changes how long a ped stays knocked out. With 0, it gets up, with the gesture.
 * @param ped Character receiving the order.
 * @param durationMs The new duration, in milliseconds
 */
declare function TaskKnockedOutSetDuration(ped: Ped, durationMs: number): void;
/**
 * Adjusts a tuning value on the knocked-out task.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param tuning Numeric tuning value for this action. Its unit and limits are not confirmed yet. Seen in the game: 0.
 */
declare function TaskKnockedOutSetTuning(ped: Ped, tuning: number): void;
/**
 * Tells the ped to leave its current vehicle.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param delayMs Delay associated with the exit request, in milliseconds. Seen in the game: 0.
 * @param exitFlags Option bits for this operation. The effect of each bit is not confirmed yet. Seen in the game: 0, 80, 1, 528, 8257, 33024, 67108929.
 */
declare function TaskLeaveAnyVehicle(ped: Ped, delayMs: number, exitFlags: number): void;
/**
 * Requests opening a seat door. The third argument accepts -1 or a positive integer. All positive values have the same effect.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param timeoutMode -1, or a positive integer: every positive value does the same.
 * @param seatIndex Seat relative to the driver. -1 selects the driver and 0 the first passenger. Available seats depend on the model.
 * @param moveBlendRatio Unitless locomotion blend value used to choose or request a gait.
 */
declare function TaskOpenVehicleDoor(ped: Ped, vehicle: Vehicle, timeoutMode: number, seatIndex: number, moveBlendRatio: number): void;
/**
 * Assigns a parachuting task to the ped.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 */
declare function TaskParachute(ped: Ped): void;
/**
 * Inserts a timed pause into the ped's tasks.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param durationMs Duration of the requested state or action, in milliseconds.
 */
declare function TaskPause(ped: Ped, durationMs: number): void;
/**
 * Tells the ped to carry out a recorded sequence.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param sequenceId ID of a sequence recorded by the script. Use its returned ID.
 */
declare function TaskPerformSequence(ped: Ped, sequenceId: number): void;
/**
 * Requests playback of a selected portion of a recorded sequence.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param sequenceId ID of a sequence recorded by the script. Use its returned ID.
 * @param startFraction First fractional playback setting. The exact mapping to sequence time is not confirmed yet. Seen in the game: 0.1, 0.2, 0.7, 0.8.
 * @param endFraction Second fractional playback setting. The exact mapping to sequence time is not confirmed yet. Seen in the game: 0.11, 0.21, 0.71, 0.81.
 */
declare function TaskPerformSequence2(ped: Ped, sequenceId: number, startFraction: number, endFraction: number): void;
/**
 * Starts sequence playback from specified progress indices.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param sequenceId ID of a sequence recorded by the script. Use its returned ID.
 * @param startIndex Start position within the sequence.
 * @param endIndex End position within the sequence.
 */
declare function TaskPerformSequenceFromProgress(ped: Ped, sequenceId: number, startIndex: number, endIndex: number): void;
/**
 * Requests the persistent-character task for the ped.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 */
declare function TaskPersistentCharacter(ped: Ped): void;
/**
 * Requests cover at the given position. The coverId argument identifies a cover point. Use zero to omit it.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param coverPosition World position at which cover is sought.
 * @param timeoutMs Time allowed to complete the action, in milliseconds.
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param coverId The identifier of a cover point
 * @param coverOption Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskPutPedDirectlyIntoCover(ped: Ped, coverPosition: Place, timeoutMs: number, optionA: boolean, coverId: number, coverOption?: boolean): void;
/**
 * Requests cover. Supply at most one source ped or vehicle. With both references set to zero, pass a world position for the source. The cover position comes next.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param sourcePed The ped they take cover from, or 0.
 * @param sourceVehicle The vehicle they take cover from, or 0.
 * @param sourcePosition The position they take cover from, without a ped or a vehicle.
 * @param coverPosition World position at which cover is sought.
 * @param timeoutMs Time allowed to complete the action, in milliseconds.
 * @param modeSwitch Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param coverId The identifier of a cover point
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskPutPedDirectlyIntoCoverFromCoords(ped: Ped, sourcePed: Ped, sourceVehicle: Vehicle, sourcePosition: Place, coverPosition: Place, timeoutMs: number, modeSwitch: boolean, coverId: number, optionA?: boolean): void;
/**
 * Tells the ped to rappel from a helicopter.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param tuning Numeric tuning value for this action. Its unit and limits are not confirmed yet.
 */
declare function TaskRappelFromHeli(ped: Ped, tuning: number): void;
/**
 * Assigns a reaction to the specified stimulus.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetEntity Entity used as the target or reference for the action.
 * @param position World position in x, y, z order.
 * @param reactionId Numeric identifier of the reaction to request.
 * @param radius Radius of the relevant area in metres. Seen in the game: 5.
 * @param reactionTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet. Seen in the game: 0.
 * @param reactionFlags Option bits for this operation. The effect of each bit is not confirmed yet. Seen in the game: 4.
 */
declare function TaskReact(ped: Ped, targetEntity: Entity, position: Place, reactionId: number, radius: number, reactionTuning: number, reactionFlags: number): void;
/**
 * Tells the ped to reload its current weapon.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 */
declare function TaskReloadWeapon(ped: Ped): void;
/**
 * Directs the ped to seek a clear line of sight to an entity.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetEntity Entity used as the target or reference for the action.
 * @param distance Distance requested by the operation, in metres.
 * @param moveBlendRatio Unitless locomotion blend value used to choose or request a gait.
 * @param searchTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet.
 */
declare function TaskSeekClearLosToEntity(ped: Ped, targetEntity: Entity, distance: number, moveBlendRatio: number, searchTuning: number): void;
/**
 * Gives the ped a task that blocks ambient events. It is a task like any other: the next task replaces it, and the block goes with it. To keep a ped on its script, use SetBlockingOfNonTemporaryEvents.
 * @param ped Ped that receives the task.
 * @param enabled true ignores ambient events while the task runs, false lets them through.
 */
declare function TaskSetBlockingOfNonTemporaryEvents(ped: Ped, enabled: boolean): void;
/**
 * Sets a spherical defensive area for the ped.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param position World position in x, y, z order.
 * @param radius Radius of the relevant area in metres.
 */
declare function TaskSetSphereDefensiveArea(ped: Ped, position: Place, radius: number): void;
/**
 * Assigns the ped a reaction task for a shocking-event instance.
 * @param ped Ped whose reaction, profile or event history is used.
 * @param eventId Instance identifier returned when the shocking event is created.
 */
declare function TaskShockingEventReact(ped: Ped, eventId: number): void;
/**
 * Makes a ped shoot, or only aim, at someone or at a point, at once and without moving.
 * @param ped Who shoots. They need a weapon in hand.
 * @param shootingData At what, and how. Its fields are below.
 */
declare function TaskShootWithWeapon(ped: Ped, shootingData: { /** 1 shoots, 0 only aims. */ mode?: number; /** Who or what to shoot at. This one or coords. */ target?: Entity; /** A point to shoot at, instead of target. */ coords?: Place; /** Stops after that many milliseconds; -1: when you say so (ClearPedTasks). */ duration?: number; /** The rhythm, e.g. FIRING_PATTERN_FULL_AUTO; 0: the weapon's own. */ firingPattern?: Hash; }): void;
/**
 * Tells the ped to move to the next seat inside the vehicle.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param seatOption Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 */
declare function TaskShuffleToNextVehicleSeat(ped: Ped, vehicle: Vehicle, seatOption?: number): void;
/**
 * Assigns a skydiving task.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 */
declare function TaskSkyDive(ped: Ped): void;
/**
 * Keeps the ped standing still for the requested time.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param durationMs Positive duration in milliseconds, or -1 to stand indefinitely. Seen in the game: -1, 10, 1000, 2000, 5000, 5500.
 */
declare function TaskStandStill(ped: Ped, durationMs: number): void;
/**
 * Starts a scenario at a specified position and heading.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param scenarioHash 32-bit identifier of a scenario type. Seen in the game: 0xAD5C9085, 878747052, 0xC439A401, 0xA98783F1, 1143020318.
 * @param position World position in x, y, z order.
 * @param heading Target heading in the game's angular convention, in degrees.
 * @param durationMs Duration of the requested state or action, in milliseconds. Seen in the game: 0, 30.
 * @param playIntro Requests the entry animation. Accepts true or false.
 * @param warp Requests immediate placement. Accepts true or false.
 * @param optionA Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 * @param blend Blend setting for the transition. The scale depends on the task. Seen in the game: 0, 0.5.
 * @param optionB Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskStartScenarioAtPosition(ped: Ped, scenarioHash: Hash, position: Place, heading: number, durationMs: number, playIntro: boolean, warp: boolean, optionA: number, blend: number, optionB?: boolean): void;
/**
 * Starts a scenario at the ped's current position.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param scenarioHash 32-bit identifier of a scenario type.
 * @param durationMs Duration of the requested state or action, in milliseconds.
 * @param playIntro Requests the entry animation. Accepts true or false.
 * @param scenarioFlags Option bits for this operation. The effect of each bit is not confirmed yet.
 * @param blend Blend setting for the transition. The scale depends on the task. Seen in the game: -1, 1.0.
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskStartScenarioInPlaceHash(ped: Ped, scenarioHash: Hash, durationMs: number, playIntro: boolean, scenarioFlags: number, blend: number, optionA?: boolean): void;
/**
 * Tells the ped to switch fishing bait.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param baitSlot Bait slot selector. Slots 0 and 1 follow distinct update paths.
 * @param baitId64 Opaque 64-bit bait value preserved by the task. Its source and full format are not confirmed yet.
 */
declare function TaskSwapFishingBait(ped: Ped, baitSlot: number, baitId64: number | string): void;
/**
 * Turns the ped to face a world position.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param position World position in x, y, z order.
 * @param durationMs Duration of the requested state or action, in milliseconds. Seen in the game: 0, 3000.
 */
declare function TaskTurnPedToFaceCoord(ped: Ped, position: Place, durationMs: number): void;
/**
 * Makes the ped turn towards an entity.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetEntity Entity used as the target or reference for the action.
 * @param durationMs Duration of the requested state or action, in milliseconds.
 * @param turnTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet. Seen in the game: -1.
 */
declare function TaskTurnPedToFaceEntity(ped: Ped, targetEntity: Entity, durationMs: number, turnTuning: number): void;
/**
 * Looks for a ped to face. The first radius applies to new candidates and the second to the current target. The last argument is a filter mask.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param searchRadius The search radius, in metres.
 * @param currentTargetRadius The radius kept for the current target, in metres.
 * @param targetFlags The peds accepted, as flags (8 bits).
 */
declare function TaskTurnToFaceClosestPed(ped: Ped, searchRadius: number, currentTargetRadius: number, targetFlags: number): void;
/**
 * Directs the ped to a nearby chain of scenarios.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param position World position in x, y, z order.
 * @param radius Radius of the relevant area in metres.
 * @param durationMs Duration of the requested state or action, in milliseconds.
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param optionB Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param optionC Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskUseNearestScenarioChainToCoord(ped: Ped, position: Place, radius: number, durationMs: number, optionA?: boolean, optionB?: boolean, optionC?: boolean): void;
/**
 * Directs the ped to use a scenario near a position.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param position World position in x, y, z order.
 * @param radius Radius of the relevant area in metres.
 * @param durationMs Duration of the requested state or action, in milliseconds.
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param optionB Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param optionC Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param optionD Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskUseNearestScenarioToCoord(ped: Ped, position: Place, radius: number, durationMs: number, optionA?: boolean, optionB?: boolean, optionC?: boolean, optionD?: boolean): void;
/**
 * Moves the ped directly into a scenario near the specified position.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param position World position in x, y, z order.
 * @param radius Radius of the relevant area in metres.
 * @param durationMs Duration of the requested state or action, in milliseconds.
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param optionB Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param optionC Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param optionD Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskUseNearestScenarioToCoordWarp(ped: Ped, position: Place, radius: number, durationMs: number, optionA?: boolean, optionB?: boolean, optionC?: boolean, optionD?: boolean): void;
/**
 * Directs the ped to use a particular scenario point.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param scenarioPoint Scenario point handle from a scenario search. Only the first 64-bit word is read.
 * @param scenarioMode Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 * @param durationMs Duration of the requested state or action, in milliseconds. Seen in the game: 0.
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param optionB Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param optionC Selector for this operation. The mapping from codes to behaviours is not confirmed yet. Seen in the game: 0.
 * @param optionD Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param blend Blend setting for the transition. The scale depends on the task. Seen in the game: 0, -1.
 * @param optionE Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param optionF Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskUseScenarioPoint(ped: Ped, scenarioPoint: Entity, scenarioMode: number, durationMs: number, optionA: boolean, optionB: boolean, optionC: number, optionD: boolean, blend: number, optionE?: boolean, optionF?: boolean): void;
/**
 * Adds a destination to the current compatible driving task. The queue holds four pending destinations. Further additions are ignored while it is full.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param destination World position to reach, in x, y, z order.
 */
declare function TaskVehicleAddNextDestination(vehicle: Vehicle, destination: Place): void;
/**
 * Tells a vehicle occupant to aim at a world position.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param aimPosition World position used for aiming.
 */
declare function TaskVehicleAimAtCoord(ped: Ped, aimPosition: Place): void;
/**
 * Tells a vehicle occupant to aim at another ped.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetPed Other character serving as the target.
 */
declare function TaskVehicleAimAtPed(ped: Ped, targetPed: Ped): void;
/**
 * Tells a driver to pursue an entity.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetEntity Entity used as the target or reference for the action.
 * @param chaseFlags Option bits for this operation. The effect of each bit is not confirmed yet. Seen in the game: 2600, 6929, 334715.
 */
declare function TaskVehicleChase(ped: Ped, targetEntity: Entity, chaseFlags: number): void;
/**
 * Directs the driver to drive straight towards a point.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param destination World position to reach, in x, y, z order.
 * @param speed Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
 * @param stopDistance Distance from the destination at which to stop. Seen in the game: 0.1.
 * @param drivingStyle 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskVehicleDriveStraightToPoint(ped: Ped, vehicle: Vehicle, destination: Place, speed: number, stopDistance: number, drivingStyle: number, optionA?: boolean): void;
/**
 * Tells the driver to take the vehicle to a world position.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param destination World position to reach, in x, y, z order.
 * @param speed Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
 * @param mode Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 * @param drivingStyle 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
 * @param stopDistance Distance from the destination at which to stop.
 * @param approachDistance Distance setting for the final approach. Its switching condition is not confirmed yet.
 */
declare function TaskVehicleDriveToCoord(ped: Ped, vehicle: Vehicle, destination: Place, speed: number, mode: number, drivingStyle: number, stopDistance: number, approachDistance: number): void;
/**
 * Directs the driver towards coordinates using an alternative driving task.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param destination World position to reach, in x, y, z order.
 * @param speed Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
 * @param drivingStyle 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
 * @param mode Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 * @param stopDistance Distance from the destination at which to stop.
 * @param approachDistance Distance setting for the final approach. Its switching condition is not confirmed yet. Seen in the game: 10.
 */
declare function TaskVehicleDriveToCoord2(vehicle: Vehicle, destination: Place, speed: number, drivingStyle: number, mode: number, stopDistance: number, approachDistance: number): void;
/**
 * Queues a vehicle-driving task towards a world destination with speed, driving flags and a distance parameter.
 * @param driver Driver assigned to the task.
 * @param vehicle Current vehicle handle.
 * @param destination Destination in world coordinates in x, y, z order.
 * @param speed Requested travel speed, unit not confirmed yet.
 * @param drivingFlags Combined driving options for the trip.
 * @param distance Distance passed to the task, likely the stopping tolerance.
 */
declare function TaskVehicleDriveToCoordLongrange(driver: Ped, vehicle: Vehicle, destination: Place, speed: number, drivingFlags: number, distance: number): void;
/**
 * Directs the driver to a destination in the supplied vehicle.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param destination World position to reach, in x, y, z order.
 * @param speed Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command. Seen in the game: 35, 40, 100.
 * @param drivingStyle 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
 * @param mode Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 * @param stopDistance Distance from the destination at which to stop.
 * @param approachDistance Distance setting for the final approach. Its switching condition is not confirmed yet. Seen in the game: 5, 1.0.
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param optionB Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskVehicleDriveToDestination(ped: Ped, vehicle: Vehicle, destination: Place, speed: number, drivingStyle: number, mode: number, stopDistance: number, approachDistance: number, optionA?: boolean, optionB?: boolean): void;
/**
 * Sets a driving destination using the shorter destination-task form.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param destination World position to reach, in x, y, z order.
 * @param speed Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
 * @param drivingStyle 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
 * @param mode Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 * @param stopDistance Distance from the destination at which to stop.
 * @param approachDistance Distance setting for the final approach. Its switching condition is not confirmed yet. Seen in the game: 1.0.
 */
declare function TaskVehicleDriveToDestination2(vehicle: Vehicle, destination: Place, speed: number, drivingStyle: number, mode: number, stopDistance: number, approachDistance?: number): void;
/**
 * The ped at the wheel drives the vehicle to a point.
 * @param vehicle Number of the vehicle.
 * @param destination Where to go.
 * @param speed In metres per second (checked in game: 5 asked, 5 reached).
 * @param stopDistance How close to stop, in metres.
 * @param drivingStyle How to drive, as flags
 */
declare function TaskVehicleDriveToPoint2(vehicle: Vehicle, destination: Place, speed: number, stopDistance: number, drivingStyle: number): void;
/**
 * Configures a vehicle task with a target entity, a world position, driving options and a direction.
 * @param driver Current world entity handle.
 * @param vehicle Current vehicle handle.
 * @param target Target of the operation supplied as an entity handle.
 * @param position Position used by the operation in x, y, z order.
 * @param speed Single-precision value. Units and limits are not known yet.
 * @param drivingFlags 32-bit integer. Which values are valid is not known yet.
 * @param mode Selects the execution mode. The complete list is not known yet.
 * @param optionA Switch accepting false or true. What it does on its own is not known yet.
 * @param optionB Switch accepting false or true. What it does on its own is not known yet.
 * @param direction Three components in x, y, z order.
 */
declare function TaskVehicleDriveToTargetWithDirection(driver: Ped, vehicle: Vehicle, target: Entity, position: Place, speed: number, drivingFlags: number, mode: number, optionA: boolean, optionB: boolean, direction: Place): void;
/**
 * Assigns the driver a free-roaming driving task.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param speed Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command. Common observed values include 16, 50, 90, 60, 100, 3.5, 10, 35.
 * @param drivingStyle How to drive: add the numbers of numbers.md together, for example 1 (stops for cars) + 128 (stops at the lights).
 * @param driveOption Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskVehicleDriveWander(ped: Ped, vehicle: Vehicle, speed: number, drivingStyle: number, driveOption?: boolean): void;
/**
 * Makes the driver escort another vehicle.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param targetVehicle Other vehicle serving as the target.
 * @param mode Selector for this operation. The mapping from codes to behaviours is not confirmed yet. Seen in the game: 3.
 * @param speed Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
 * @param drivingStyle 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
 * @param followDistance Requested separation from the target. Seen in the game: -1.
 */
declare function TaskVehicleEscort(ped: Ped, vehicle: Vehicle, targetVehicle: Vehicle, mode: number, speed: number, drivingStyle: number, followDistance: number): void;
/**
 * Tells the driver to follow an entity in the vehicle.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param targetEntity Entity used as the target or reference for the action.
 * @param speed Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
 * @param drivingStyle 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
 * @param followDistance Requested separation from the target.
 * @param followOption Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskVehicleFollow(ped: Ped, vehicle: Vehicle, targetEntity: Entity, speed: number, drivingStyle: number, followDistance: number, followOption?: boolean): void;
/**
 * Requests travel to a point. A zero or negative speed is replaced with 64. The stopping distance is passed separately.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param destination World position to reach, in x, y, z order.
 * @param speed Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
 * @param drivingStyle 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
 * @param stopDistance Distance from the destination at which to stop.
 */
declare function TaskVehicleGotoNavmesh(ped: Ped, vehicle: Vehicle, destination: Place, speed: number, drivingStyle: number, stopDistance: number): void;
/**
 * Assigns a mission with a target to the driver. Mission type 4 is ignored. Enabling the last option sets the flag with value 512 in the driving style.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param targetEntity The entity aimed at.
 * @param missionType Numeric selector for the vehicle mission.
 * @param speed Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
 * @param drivingStyle 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
 * @param radius Radius of the relevant area in metres.
 * @param approachDistance Distance setting for the final approach. Its switching condition is not confirmed yet.
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskVehicleMission(ped: Ped, vehicle: Vehicle, targetEntity: Entity, missionType: number, speed: number, drivingStyle: number, radius: number, approachDistance: number, optionA?: boolean): void;
/**
 * Assigns a vehicle mission with a coordinate target.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param destination World position to reach, in x, y, z order.
 * @param missionType Numeric selector for the vehicle mission. Seen in the game: 4, 33.
 * @param speed Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
 * @param drivingStyle 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
 * @param radius Radius of the relevant area in metres. Seen in the game: 5.
 * @param approachDistance Distance setting for the final approach. Its switching condition is not confirmed yet. Seen in the game: 15, 20.
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskVehicleMissionCoorsTarget(ped: Ped, vehicle: Vehicle, destination: Place, missionType: number, speed: number, drivingStyle: number, radius: number, approachDistance: number, optionA?: boolean): void;
/**
 * Assigns a driving mission targeting a ped.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param targetPed Other character serving as the target.
 * @param missionType Numeric selector for the vehicle mission.
 * @param speed Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
 * @param drivingStyle 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
 * @param radius Radius of the relevant area in metres.
 * @param approachDistance Distance setting for the final approach. Its switching condition is not confirmed yet.
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskVehicleMissionPedTarget(ped: Ped, vehicle: Vehicle, targetPed: Ped, missionType: number, speed: number, drivingStyle: number, radius: number, approachDistance: number, optionA?: boolean): void;
/**
 * Requests parking at the given position. Heading is in degrees. The second angle is in degrees. Its exact purpose is not confirmed yet.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param position World position in x, y, z order.
 * @param heading Target heading in the game's angular convention, in degrees.
 * @param mode Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 * @param angleDegrees An angle, in degrees
 * @param keepEngineOn Requests keeping the engine running. Accepts true or false.
 */
declare function TaskVehiclePark(ped: Ped, vehicle: Vehicle, position: Place, heading: number, mode: number, angleDegrees: number, keepEngineOn: boolean): void;
/**
 * Tells a vehicle occupant to shoot towards a position.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param aimPosition World position used for aiming.
 * @param firingTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet.
 */
declare function TaskVehicleShootAtCoord(ped: Ped, aimPosition: Place, firingTuning: number): void;
/**
 * Tells a vehicle occupant to shoot at a ped.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetPed Other character serving as the target.
 * @param firingTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet.
 */
declare function TaskVehicleShootAtPed(ped: Ped, targetPed: Ped, firingTuning: number): void;
/**
 * Makes the driver perform a temporary driving action.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param actionId Numeric code selecting a driving manoeuvre. Seen in the game: 3, 33, 22, 34, 38.
 * @param durationMs Duration of the requested state or action, in milliseconds. Seen in the game: 1000, 4000, 2000, 3000, 1200, 5500, 9500.
 */
declare function TaskVehicleTempAction(ped: Ped, vehicle: Vehicle, actionId: number, durationMs: number): void;
/**
 * Requests a temporary maneuver with two additional options. Accepts a positive duration or -1.
 * @param ped Current ped handle.
 * @param taskVehicle Valid vehicle to receive the task.
 * @param tempAction Temporary maneuver code supported by this vehicle.
 * @param tempDuration Strictly positive duration or -1 for special handling.
 * @param taskOptionA First command option. Effect not confirmed yet.
 * @param taskOptionB Second command option. Effect not confirmed yet.
 */
declare function TaskVehicleTempActionWithOptions(ped: Ped, taskVehicle: Vehicle, tempAction: number, tempDuration: number, taskOptionA?: boolean, taskOptionB?: boolean): void;
/**
 * Sends a temporary maneuver directly to the vehicle without supplying a driver character.
 * @param taskVehicle Valid vehicle to receive the task.
 * @param tempAction Temporary maneuver code supported by this vehicle.
 * @param tempDuration Strictly positive duration or -1 for special handling.
 */
declare function TaskVehicleTempActionWithoutDriver(taskVehicle: Vehicle, tempAction: number, tempDuration: number): void;
/**
 * Tells the ped to walk away from an entity.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetEntity Entity used as the target or reference for the action.
 */
declare function TaskWalkAway(ped: Ped, targetEntity: Entity): void;
/**
 * Directs two peds to wander and converse.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetPed Other character serving as the target.
 */
declare function TaskWanderAndConverseWithPed(ped: Ped, targetPed: Ped): void;
/**
 * Directs the ped to wander within an area.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param position World position in x, y, z order.
 * @param radius Radius of the relevant area in metres.
 * @param wanderTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet.
 * @param pauseTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet.
 * @param wanderOption Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskWanderInArea(ped: Ped, position: Place, radius: number, wanderTuning: number, pauseTuning: number, wanderOption?: boolean): void;
/**
 * Lets the ped wander within a specified volume.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param volumeId Identifier of the volume to wander inside.
 * @param wanderTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet.
 * @param pauseTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet.
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TaskWanderInVolume(ped: Ped, volumeId: number, wanderTuning: number, pauseTuning: number, optionA?: boolean): void;
/**
 * Asks the ped to wander within a recognized volume shape. An option adds scenario handling.
 * @param ped Current ped handle.
 * @param shapeId Shape ID accepted by the closest point query.
 * @param wanderTuning First wander setting, unit unknown.
 * @param pauseTuning Second wander setting, effect on pauses not confirmed yet.
 * @param useScenarioWrapper True to include the shared scenario handling.
 */
declare function TaskWanderInVolumeShape(ped: Ped, shapeId: number, wanderTuning: number, pauseTuning: number, useScenarioWrapper: boolean): void;
/**
 * Lets the ped wander using its standard wander task.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param wanderTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet. Seen in the game: 40000.
 * @param wanderFlags Option bits for this operation. The effect of each bit is not confirmed yet. Seen in the game: 0, 1.
 */
declare function TaskWanderStandard(ped: Ped, wanderTuning: number, wanderFlags: number): void;
/**
 * Lets the ped wander while swimming.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param swimTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet.
 */
declare function TaskWanderSwim(ped: Ped, swimTuning: number): void;
/**
 * Assigns a task that places the ped in a vehicle seat.
 * @param ped Existing ped to place in the vehicle. Check the result after the task.
 * @param vehicle Existing vehicle with usable seats.
 * @param seatIndex -1 for the driver, when the seat is free
 */
declare function TaskWarpPedIntoVehicle(ped: Ped, vehicle: Vehicle, seatIndex: number): void;
/**
 * Terminates the specified game script thread.
 * @param threadId ID of a game script thread returned by the thread iterator.
 */
declare function TerminateThread(threadId: number): void;
/**
 * Probes vertically for water and writes the elevation. The unsigned result is a probe code.
 * @param position World-space location as x, y and z in metres.
 * @param waterFlags Bit mask controlling the water probe. Accepted combinations extend beyond the examples.
 * @returns status (uint32) - 0 on failure. Codes 1 and 2 both supply a height. The distinction between those two hit classes is not confirmed yet. ; height (number) - Water surface elevation.
 */
declare function TestVerticalProbeAgainstAllWater(position: Place, waterFlags: number): [number, number];
/**
 * Returns the elapsed time in seconds since the event associated with the ped's last shot.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @returns The elapsed time in seconds since the event associated with the ped's last shot.
 */
declare function TimeSincePedLastShot(ped: Ped): number;
/**
 * Toggles a GPS flag on an active route slot owned by the current context. Its visible effect is unknown.
 * @param slot Owned active GPS route slot, from 0 to 3.
 */
declare function ToggleGpsRouteSlotFlag(slot: number): void;
/**
 * Requests a flinch relative to the point. The radius is subtracted from the distance, with a minimum of zero.
 * @param playerPed World ped controlled by the player. Use PlayerPedId().
 * @param position World coordinates of the point, in metres.
 * @param radius Distance deducted from the separation between the player ped and the supplied point.
 */
declare function TogglePlayerPedFlinch(playerPed: Ped, position: Place, radius: number): void;
/**
 * Checks the persistent character's current owner and requests a transfer or release.
 * @param character Persistent character reference to transfer.
 * @param ownerThread Expected owner thread, often the current one.
 * @param ownerTag Current one-byte owner tag.
 * @param newThread Receiving thread or zero in observed release calls.
 * @param newTag New one-byte tag, 255 with a zero thread.
 * @returns Boolean result of the operation.
 */
declare function TransferPerscharOwnership(character: Entity, ownerThread: number, ownerTag: number, newThread: number, newTag: number): boolean;
/**
 * Applies localized dirt to a vehicle at the supplied position in world or vehicle coordinates.
 * @param vehicle Live vehicle whose component or surface the operation accesses.
 * @param effectPosition Dirt application point in x, y, z order, in world units. The worldSpace flag selects the coordinate system.
 * @param dirtAmount Magnitude of the localized dirt effect. A value of 10 is attested. Units and bounds are unknown.
 * @param worldSpace True converts a world position into vehicle coordinates. False takes the position relative to the vehicle.
 */
declare function TriggerLocalizedDirtAtCoord(vehicle: Vehicle, effectPosition: Place, dirtAmount: number, worldSpace: boolean): void;
/**
 * Triggers the named music event and returns the audio system's acknowledgement.
 * @param eventHash Name key of the music event to trigger.
 * @returns The music system's boolean acknowledgement of the event request.
 */
declare function TriggerMusicEventWithHash(eventHash: Hash): boolean;
/**
 * Triggers the sonar blip through the HUD.
 */
declare function TriggerSonarBlip(): void;
/**
 * Requests a sonar marker for an entity. A visible effect is not confirmed yet.
 * @param entity Live world entity whose state is queried or changed.
 */
declare function TriggerSonarBlipOnEntity(entity: Entity): void;
/**
 * Requests a train whistle signal.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param whistleId Selector for the train whistle sound or pattern.
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param optionB Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function TriggerTrainWhistle(vehicle: Vehicle, whistleId: number, optionA?: boolean, optionB?: boolean): void;
/**
 * Tries to assign the persistent character to the specified thread. An existing matching owner also succeeds. A lower or equal current tag can block a takeover.
 * @param character Live persistent-character reference.
 * @param contextId Identifier for the owning context.
 * @param ownerTag Owner discriminator in the range 0 through 255.
 * @returns Boolean result of the operation.
 */
declare function TryClaimPerscharOwnership(character: Entity, contextId: number, ownerTag: number): boolean;
/**
 * Looks up spatial data by bone key. The exact meaning of the bounds remains uncertain.
 * @param entity World entity to resolve.
 * @param boneKey Key used for the bone transform.
 * @returns found (boolean) - True when the game found it. ; first (bytes[16]) - The first bound. ; second (bytes[16]) - The second one. ; flag (boolean) - A flag whose meaning is not confirmed yet.
 */
declare function TryGetEntityBoneBounds(entity: Entity, boneKey: number): [boolean, string, string, boolean];
/**
 * Reads where a bone of the entity is, and how it is turned.
 * @param entity Handle of the target entity.
 * @param boneKey 32-bit key for the spatial entry to look up.
 * @param mode Processing mode. The full mapping is not confirmed yet.
 * @returns found (boolean) - True when the game found it. ; position (vector3) - Where the bone is. ; rotation (vector3) - Its rotation.
 */
declare function TryGetEntityBoneTransform(entity: Entity, boneKey: number, mode: boolean): [boolean, Vector3, Vector3];
/**
 * Looks up a group entry and returns its code.
 * @param entryId Identifier of the registry entry.
 * @returns found (boolean) - True when the game found it. ; displayCode (uint32) - The code of the entry.
 */
declare function TryGetGroupDisplayCode(entryId: number): [boolean, number];
/**
 * Looks up a group record and its entries.
 * @param key Lookup key for the selected registry. Its accepted keys are not known yet.
 * @returns found (boolean) - True when the game found it. ; entries (bytes[16]) - The entries.
 */
declare function TryGetGroupDisplayEntries(key: number): [boolean, string];
/**
 * Looks up a record variant in the group registry. Zero selects the base record.
 * @param key Lookup key for the selected registry. Its accepted keys are not known yet.
 * @param variant One-byte variant code or zero for the base record.
 * @returns found (boolean) - True when the game found it. ; data (bytes[24]) - The variant.
 */
declare function TryGetGroupDisplayVariantData(key: number, variant: number): [boolean, string];
/**
 * Looks up a whole number of a group by two keys.
 * @param groupKey Parameter group key.
 * @param entryKey Parameter key within that group.
 * @returns found (boolean) - True when the game found it. ; value (integer) - The parameter.
 */
declare function TryGetGroupParameterInt(groupKey: number, entryKey: number): [boolean, number];
/**
 * Looks up a managed value by key.
 * @param recordKey Key used to look up the record. Signed 32-bit input. Which values are valid is not known yet.
 * @returns value (int64) - The value. ; found (boolean) - True when the game found it.
 */
declare function TryGetManagedValueByKey(recordKey: number): [number | string, boolean];
/**
 * Reads a boolean field from a record.
 * @param recordKey Key of the record to read.
 * @param fieldKey Key of the requested field.
 * @param selector Lookup selector, range not confirmed yet.
 * @returns found (boolean) - True if the field could be read as the requested type. ; output (boolean) - Boolean field value.
 */
declare function TryGetRecordBool(recordKey: number, fieldKey: number, selector: number): [boolean, boolean];
/**
 * Reads a whole number in a record.
 * @param recordId Key of the record to read.
 * @param fieldKey Key of the requested field.
 * @param selector Lookup selector, range not confirmed yet.
 * @returns found (boolean) - True when the game found it. ; value (integer) - The number; a decimal one loses its decimals.
 */
declare function TryGetRecordInt(recordId: number, fieldKey: number, selector: number): [boolean, number];
/**
 * Reads three float components from a record field.
 * @param recordKey Key of the record to read.
 * @param fieldKey Key of the requested field.
 * @param selector Lookup selector, range not confirmed yet.
 * @returns found (boolean) - True if the field could be read as the requested type. ; output (bytes[16]) - Three consecutive floats.
 */
declare function TryGetRecordTriple(recordKey: number, fieldKey: number, selector: number): [boolean, string];
/**
 * Looks up an eight-byte value by key in the current registry.
 * @param recordKey Key used to look up the record. Unsigned integer input. Which values are valid is not known yet.
 * @returns found (boolean) - True when the game found it. ; value (int64) - The value.
 */
declare function TryGetScriptRegistryValue(recordKey: number): [boolean, number | string];
/**
 * Reads the saved deadline of an event.
 * @param eventId Event key to look up.
 * @returns found (boolean) - True when the game found it. ; deadline (integer) - The deadline.
 */
declare function TryGetWorldEventDeadline(eventId: number): [boolean, number];
/**
 * Requests a deadline for an identifier by adding the duration to the current timer. A conflicting existing entry can make the request fail. Observed intervals suggest milliseconds.
 * @param eventId Event key to schedule.
 * @param duration Delay added to the timer, likely in milliseconds.
 * @returns Boolean.
 */
declare function TrySetWorldEventDelay(eventId: number, duration: number): boolean;
/**
 * Shows a big message in the middle of the screen, as when a mission ends.
 * @param header The line above.
 * @param text The big text.
 * @param subtext The line below
 * @param seconds How long it stays, 5 by default
 * @returns The number of the message, for UiFeedRemoveMessage; 0 when the game refuses it.
 */
declare function UiFeedPostCentral(header: string, text: string, subtext?: string, seconds?: number): number;
/**
 * Shows a short line during a scene.
 * @param text The text.
 * @param seconds How long it stays, 5 by default
 * @returns The number of the message, for UiFeedRemoveMessage; 0 when the game refuses it.
 */
declare function UiFeedPostCinematicTicker(text: string, seconds?: number): number;
/**
 * Shows a red banner at the top of the screen.
 * @param text The text.
 * @param seconds How long it stays, 5 by default
 * @param style The look, one of the game
 * @returns The number of the message, for UiFeedRemoveMessage; 0 when the game refuses it.
 */
declare function UiFeedPostGameUpdate(text: string, seconds?: number, style?: Hash): number;
/**
 * Shows a piece of advice, without a button.
 * @param text The text.
 * @param seconds How long it stays, 5 by default
 * @returns The number of the message, for UiFeedRemoveMessage; 0 when the game refuses it.
 */
declare function UiFeedPostHelp(text: string, seconds?: number): number;
/**
 * Shows the title of a mission, as when it begins.
 * @param title The title.
 * @param seconds How long it stays, 5 by default
 * @param style The look, one of the game
 * @returns The number of the message, for UiFeedRemoveMessage; 0 when the game refuses it.
 */
declare function UiFeedPostMission(title: string, seconds?: number, style?: Hash): number;
/**
 * Shows a short line at the side of the screen.
 * @param text The text.
 * @param seconds How long it stays, 5 by default
 * @returns The number of the message, for UiFeedRemoveMessage; 0 when the game refuses it.
 */
declare function UiFeedPostTicker(text: string, seconds?: number): number;
/**
 * Shows a notification: a title and a text in a frame.
 * @param title The title.
 * @param description The text below
 * @param seconds How long it stays, 5 by default
 * @returns The number of the message, for UiFeedRemoveMessage; 0 when the game refuses it.
 */
declare function UiFeedPostToast(title: string, description?: string, seconds?: number): number;
/**
 * Removes a message before its time.
 * @param channel The channel of the function that posted it: 1 central, 2 scene, 3 update, 4 help, 6 mission, 11 ticker, 12 toast.
 * @param messageId What that function returned.
 */
declare function UiFeedRemoveMessage(channel: number, messageId: number): void;
/**
 * Clears a registered horizontal prompt orientation.
 * @param orientationId Registration token from UiPromptSetRegisterHorizontalOrientation.
 */
declare function UiPromptClearHorizontalOrientation(orientationId: number): void;
/**
 * Shows a prompt only near an entity of the world: the hood of a car, a character to talk to.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param entity The vehicle, the character or the object that carries the prompt.
 */
declare function UiPromptContextSetEntity(prompt: number, entity: Entity): void;
/**
 * Gives the point from which the radius of a prompt is measured.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param position A place of the world, in metres. After UiPromptContextSetEntity, an offset from the entity.
 */
declare function UiPromptContextSetPoint(prompt: number, position: Place): void;
/**
 * Sets how close to its point or its entity the player must be for a prompt to show.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param radius Sphere or interaction radius in world metres. Use a nonnegative distance.
 */
declare function UiPromptContextSetRadius(prompt: number, radius: number): void;
/**
 * Shows a prompt only inside a volume: a zone of the world (box, cylinder...), nothing to do with sound.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param volumeId Handle of a world volume, as returned by CreateVolumeByHash.
 */
declare function UiPromptContextSetVolume(prompt: number, volumeId: number): void;
/**
 * Creates a prompt of the game for a command, in a group.
 * @param groupId The prompt group.
 * @param actionHash The game command the prompt shows (for example 0xB001E5ED).
 * @returns The prompt, or a negative value.
 */
declare function UiPromptCreateForControlAction(groupId: number, actionHash: Hash): number;
/**
 * Deletes a registered or allocated interaction prompt.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 */
declare function UiPromptDelete(prompt: number): void;
/**
 * Checks whether the hold interaction on a prompt has completed.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @returns True if the hold interaction on a prompt has completed.
 */
declare function UiPromptHasHoldModeCompleted(prompt: number): boolean;
/**
 * Checks whether an interaction prompt is enabled.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @returns True if an interaction prompt is enabled.
 */
declare function UiPromptIsEnabled(prompt: number): boolean;
/**
 * Checks whether a prompt was just pressed on the current frame.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @returns True if a prompt was just pressed on the current frame.
 */
declare function UiPromptIsJustPressed(prompt: number): boolean;
/**
 * Checks whether the prompt input is held.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @returns True if the prompt input is held.
 */
declare function UiPromptIsPressed(prompt: number): boolean;
/**
 * Checks whether a prompt handle resolves to a live prompt.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @returns True if a prompt handle resolves to a live prompt.
 */
declare function UiPromptIsValid(prompt: number): boolean;
/**
 * Allocates an interaction prompt for configuration before registration.
 * @returns Handle of the new prompt. Configure it, finish registration, then delete it after use.
 */
declare function UiPromptRegisterBegin(): number;
/**
 * Finishes registration of a configured interaction prompt.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 */
declare function UiPromptRegisterEnd(prompt: number): void;
/**
 * Selects the allowed action for a prompt.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param allowedAction Name or 32-bit hash of an allowed action. The list contains 858 identifiers. Examples are 0x7F8D09B8 and 0x098C0832. An unknown name falls back to index 0.
 */
declare function UiPromptSetAllowedAction(prompt: number, allowedAction: Hash): void;
/**
 * Sets or removes an attribute of a prompt.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param attribute 0 to 127. 0: enabled
 * @param enabled true sets the attribute, false removes it.
 */
declare function UiPromptSetAttribute(prompt: number, attribute: number, enabled: boolean): void;
/**
 * Binds an input action to an interaction prompt.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param actionHash 32-bit identifier of the input action to query or bind.
 * @returns The rank of this command in the prompt: 0 for the first, 1 for the second. 4: the game refuses this command, or does not know the prompt.
 */
declare function UiPromptSetControlAction(prompt: number, actionHash: Hash): number;
/**
 * Enables or disables an interaction prompt.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param enabled True enables the named behaviour and false disables it.
 */
declare function UiPromptSetEnabled(prompt: number, enabled: boolean): void;
/**
 * Configures automatic progress for a hold prompt.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param autoFillTime First timing value, likely for automatic filling. Its unit is unknown.
 * @param holdTime Second timing value, likely for holding the control. Its unit is unknown.
 */
declare function UiPromptSetHoldAutoFillMode(prompt: number, autoFillTime: number, holdTime: number): void;
/**
 * Configures a prompt for an indefinite hold.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 */
declare function UiPromptSetHoldIndefinitelyMode(prompt: number): void;
/**
 * Configures a prompt to complete after a timed hold.
 * @param prompt Registered prompt ID.
 * @param holdTime Positive hold value, unit not confirmed yet.
 */
declare function UiPromptSetHoldMode(prompt: number, holdTime: number): void;
/**
 * Gives a prompt your own text; UiPromptSetText only takes a text of the game.
 * @param prompt The prompt, from UiPromptRegisterBegin.
 * @param text The text of the action.
 * @returns false when the prompt does not exist.
 */
declare function UiPromptSetLiteralText(prompt: number, text: string): boolean;
/**
 * Configures automatic progress for a repeated-press prompt.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param autoFillTimeMs Time in milliseconds used to compute the automatic rate. Zero disables this rate.
 * @param pressCount Presses needed for full progress. Zero disables the gain.
 */
declare function UiPromptSetMashAutoFillMode(prompt: number, autoFillTimeMs: number, pressCount: number): void;
/**
 * Configures a prompt for indefinite repeated presses.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 */
declare function UiPromptSetMashIndefinitelyMode(prompt: number): void;
/**
 * Configures four progress settings for manual repeated presses.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param increasePerPress Manual progress setting stored as the per-press gain coefficient.
 * @param decaySpeed Manual progress decay coefficient. Its sign is inverted internally.
 * @param growthSpeed Progress growth speed while pressed in manual mode. The time base is not confirmed yet.
 * @param initialProgress Initial progress setting copied to the current and initial progress fields. Its range is not confirmed yet.
 */
declare function UiPromptSetMashManualMode(prompt: number, increasePerPress: number, decaySpeed: number, growthSpeed: number, initialProgress: number): void;
/**
 * Sets how quickly progress decays in manual repeated-press mode.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param decaySpeed Rate of progress loss. The time base is not confirmed yet.
 */
declare function UiPromptSetMashManualModeDecaySpeed(prompt: number, decaySpeed: number): void;
/**
 * Sets the progress gained per press in manual repeated-press mode.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param increasePerPress Progress gained on each additional press.
 */
declare function UiPromptSetMashManualModeIncreasePerPress(prompt: number, increasePerPress: number): void;
/**
 * Sets the speed of progress growth while the input is pressed in manual mode.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param growthSpeed Rate of progress growth during a press. The time base is not confirmed yet.
 */
declare function UiPromptSetMashManualModePressedGrowthSpeed(prompt: number, growthSpeed: number): void;
/**
 * Configures a prompt to complete after a number of presses.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param pressCount Number of presses required, at least 1.
 */
declare function UiPromptSetMashMode(prompt: number, pressCount: number): void;
/**
 * Configures a repeated-press prompt with resistance.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param pressCount Number of presses required, at least 1.
 * @param resistance Positive coefficient controlling loss relative to progress per press.
 * @param progressFraction Progress fraction in the inclusive range 0-1.
 */
declare function UiPromptSetMashWithResistanceMode(prompt: number, pressCount: number, resistance: number, progressFraction: number): void;
/**
 * Selects timed-press mode for an interaction prompt.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param durationMs Press duration in milliseconds. Values below 500 are ignored.
 */
declare function UiPromptSetPressedTimedMode(prompt: number, durationMs: number): void;
/**
 * Selects the priority used to order the prompt.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param priority Priority index. Indices 0, 1, 2, 3 and 4 select weights -1, 0, 1000, 2000 and 3000 respectively.
 */
declare function UiPromptSetPriority(prompt: number, priority: number): void;
/**
 * Registers a horizontal orientation for prompts.
 * @returns Registration token used to clear the horizontal orientation.
 */
declare function UiPromptSetRegisterHorizontalOrientation(): number;
/**
 * Configures a prompt for rotational input.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param rotationAmount Rotational progress setting. Its angular unit is not confirmed yet.
 * @param rotationMode Rotation mode or direction selector. Both its symbolic values and direction convention are not confirmed yet.
 */
declare function UiPromptSetRotateMode(prompt: number, rotationAmount: number, rotationMode: number): void;
/**
 * Selects one of the two standard interaction modes.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param standardMode Standard behaviour selector. Only 0 and 1 are accepted.
 */
declare function UiPromptSetStandardMode(prompt: number, standardMode: number): void;
/**
 * Selects a hold preset for a prompt.
 * @param prompt Registered prompt ID.
 * @param modeKey Nonzero preset hash.
 */
declare function UiPromptSetStandardizedHoldMode(prompt: number, modeKey: Hash): void;
/**
 * Sets the prompt text from a label key. Zero clears the text.
 * @param prompt ID of the prompt to update.
 * @param labelHash Text key to display, or zero to clear the text.
 */
declare function UiPromptSetText(prompt: number, labelHash: Hash): void;
/**
 * Selects the transport context used by an interaction prompt.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param transportMode Transport context index from 0 through 2. The physical transport categories are not confirmed yet.
 */
declare function UiPromptSetTransportMode(prompt: number, transportMode: number): void;
/**
 * Enables the selected prompt type by index.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param typeIndex Index of the prompt type to enable. The permitted set has not been established.
 */
declare function UiPromptSetType(prompt: number, typeIndex: number): void;
/**
 * Enables or disables urgent pulsing on an interaction prompt.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param enabled True enables the named behaviour and false disables it.
 */
declare function UiPromptSetUrgentPulsingEnabled(prompt: number, enabled: boolean): void;
/**
 * Shows or hides an interaction prompt.
 * @param prompt Prompt handle returned by UiPromptRegisterBegin.
 * @param visible True displays the prompt and false hides it.
 */
declare function UiPromptSetVisible(prompt: number, visible: boolean): void;
/**
 * Clears the objective cached for display by the UI log.
 */
declare function UilogClearCachedObjective(): void;
/**
 * Shows the objective written by UilogSetCachedObjective.
 * @param durationMs How long it stays, in milliseconds. 0 does not count down.
 */
declare function UilogPrintCachedObjective(durationMs: number): void;
/**
 * Writes the objective of the mission; UilogPrintCachedObjective shows it.
 * @param text What the player has to do, about 160 characters at most.
 * @returns true when the game took it.
 */
declare function UilogSetCachedObjective(text: string): boolean;
/**
 * Removes the ped's handcuffed state.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 */
declare function UncuffPed(ped: Ped): void;
/**
 * Requests playback to resume on a frozen station and allows time offset changes again.
 * @param stationKey Hash of an existing radio station.
 */
declare function UnfreezeRadioStationByHash(stationKey: Hash): void;
/**
 * Releases a camera data dictionary requested by the script.
 * @param dictHash 32-bit name hash of the camera data dictionary. Use the same identifier for load, test and release.
 */
declare function UnloadCameraDataDict(dictHash: Hash): void;
/**
 * Reads the lootable flag of an unlock.
 * @param unlockHash Key identifying the unlock whose state is read.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns True if the unlock exists and has the lootable flag.
 */
declare function UnlockIsLootable(unlockHash: Hash, reserved?: number): boolean;
/**
 * Reads the new-entry flag for an unlock.
 * @param unlockHash Key identifying the unlock whose state is read. Seen in the game: 0xFA6B2080.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns True if the unlock exists and is marked new.
 */
declare function UnlockIsNew(unlockHash: Hash, reserved?: number): boolean;
/**
 * Reads the unlocked state of a named unlock.
 * @param unlockHash Key identifying the unlock whose state is read. Seen in the game: 0x35FBEA7B, 0x4746FC61, 0x01BAD7D5, 0xB8B5876A, 0x53FFAFBE.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns True if the unlock exists and its unlocked flag is set.
 */
declare function UnlockIsUnlocked(unlockHash: Hash, reserved?: number): boolean;
/**
 * Reads the visibility flag of an unlock.
 * @param unlockHash Key identifying the unlock whose state is read. Seen in the game: 0x9DEA54FB, 0x74113C00, vehiclepreset_dominatorbuggy_pv_preset1 (0xFBC312FD), vehiclepreset_elegy_pv_preset1 (0xFDC63D86), 0x58AA0CBE.
 * @param reserved Compatibility argument. Pass 0, the value used for this lookup.
 * @returns True if the unlock exists and its visibility flag is set.
 */
declare function UnlockIsVisible(unlockHash: Hash, reserved?: number): boolean;
/**
 * Releases the minimap's fixed orientation.
 */
declare function UnlockMinimapAngle(): void;
/**
 * Unlocks a mission news story for broadcast.
 * @param newsStory Identifier of the mission news story to inspect or unlock.
 */
declare function UnlockMissionNewsStory(newsStory: number): void;
/**
 * Marks an unlock entry as new or clears that mark if the initial check succeeds.
 * @param unlockHash Unlock entry key.
 * @param isNew Marks the entry as new when true.
 * @param reserved Slot read and then replaced by an internal setting, zero in all observed calls.
 */
declare function UnlockSetNew(unlockHash: Hash, isNew: boolean, reserved?: number): void;
/**
 * Releases a script's interior streaming pin.
 * @param interior Identifier returned by an interior lookup.
 */
declare function UnpinInterior(interior: number): void;
/**
 * Releases a map pin obtained by this script.
 * @param pin Integer pin returned by PinMapEntity or PinClosestMapEntity. Keep it until release.
 */
declare function UnpinMapEntity(pin: number): void;
/**
 * Releases part of the current script's ambient-ped reservation.
 * @param count Positive number to release, at most the number currently reserved by the same game script. Seen in the game: 1, 2.
 */
declare function UnreserveAmbientPeds(count: number): void;
/**
 * Copies fields from a managed object of the expected type to an inventory record. A missing record or incompatible type gives false.
 * @param inventoryId Identifies the inventory or entry to resolve.
 * @param entryId Identifier of the registry entry.
 * @param descriptor A valid managed object of the expected class. A raw number or byte buffer cannot supply this object.
 * @returns Boolean. A missing record or incompatible type gives false.
 */
declare function UpdateInventoryEntryFromDescriptor(inventoryId: number, entryId: number, descriptor: number | string): boolean;
/**
 * Updates the position, dimensions and orientation of a navigation obstruction.
 * @param obstacle Handle returned for a navigation blocking object.
 * @param position World-space location as x, y and z in metres.
 * @param dimensions Size on the three local axes of the navigation obstruction.
 * @param heading Orientation angle. The angular unit and positive direction are not confirmed yet.
 * @param nodeFlags Bit mask selecting navigation options. The complete bit assignments are not confirmed yet.
 */
declare function UpdateNavmeshBlockingObject(obstacle: number, position: Place, dimensions: Place, heading: number, nodeFlags: number): void;
/**
 * Tells where the player is with the text asked by DisplayOnscreenKeyboard.
 * @returns -1: nothing was asked yet; 0: the player is typing; 1: confirmed; 2: cancelled.
 */
declare function UpdateOnscreenKeyboard(): number;
/**
 * Updates the ped's wound effect.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param intensity Wound-effect strength from 0 to 1 inclusive. Zero clears the active state.
 */
declare function UpdatePedWoundEffect(ped: Ped, intensity: number): void;
/**
 * Updates an ongoing player teleport and returns its Boolean status.
 * @param player Local player index returned by GetPlayerIndex().
 * @returns Teleport update status. The exact transition indicated by true is not confirmed yet.
 */
declare function UpdatePlayerTeleport(player: number): boolean;
/**
 * Changes the duration of the ped's hands-up task.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param durationMs Duration of the requested state or action, in milliseconds.
 */
declare function UpdateTaskHandsUpDuration(ped: Ped, durationMs: number): void;
/**
 * Processes an existing volume and can then release it. Returns whether the volume was found.
 * @param volumeId Identifier of the volume to process.
 * @param release True also requests release.
 * @returns The outcome of the test described here.
 */
declare function UpdateVolumeAndOptionallyRelease(volumeId: number, release: boolean): boolean;
/**
 * Chooses the file in which the next effect is looked up.
 * @param assetHash Name of the effect file, for example scr_act_race_st, or its key.
 */
declare function UseParticleFxAsset(assetHash: Hash): void;
/**
 * Gives the network ID of a vehicle: the same number for every player.
 * @param vehicle The vehicle.
 * @returns Its network ID, or 0 when only your game has it.
 */
declare function VehToNet(vehicle: Vehicle): number;
/**
 * Checks whether vehicle waypoint playback is paused.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @returns true if vehicle waypoint playback is paused, otherwise false.
 */
declare function VehicleWaypointPlaybackGetIsPaused(vehicle: Vehicle): boolean;
/**
 * Overrides the speed of vehicle waypoint playback.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param speed Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
 */
declare function VehicleWaypointPlaybackOverrideSpeed(vehicle: Vehicle, speed: number): void;
/**
 * Pauses waypoint playback on the vehicle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 */
declare function VehicleWaypointPlaybackPause(vehicle: Vehicle): void;
/**
 * Resumes waypoint playback on the vehicle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 */
declare function VehicleWaypointPlaybackResume(vehicle: Vehicle): void;
/**
 * Restores the recording's default playback speed for the vehicle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 */
declare function VehicleWaypointPlaybackUseDefaultSpeed(vehicle: Vehicle): void;
/**
 * Moves the ped out of its vehicle.
 * @param ped Ped being examined or modified. Use a live ped handle.
 */
declare function WarpPedOutOfVehicle(ped: Ped): void;
/**
 * Reads the event cancellation flag.
 * @returns true if marked cancelled.
 */
declare function WasEventCanceled(): boolean;
/**
 * Checks whether the ped died in a stealth kill.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped died in a stealth kill, otherwise false.
 */
declare function WasPedKilledByStealth(ped: Ped): boolean;
/**
 * Checks whether a takedown killed the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if a takedown killed the ped, otherwise false.
 */
declare function WasPedKilledByTakedown(ped: Ped): boolean;
/**
 * Tells whether a ped is knocked out.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true while the ped is knocked out, otherwise false.
 */
declare function WasPedKnockedOut(ped: Ped): boolean;
/**
 * Checks whether the ped's skeleton was updated.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true if the ped's skeleton was updated, otherwise false.
 */
declare function WasPedSkeletonUpdated(ped: Ped): boolean;
/**
 * Checks whether the ped's waypoint playback is paused.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @returns true if the ped's waypoint playback is paused, otherwise false.
 */
declare function WaypointPlaybackGetIsPaused(ped: Ped): boolean;
/**
 * Overrides the ped's speed during waypoint playback.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param speed Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param blend Blend setting for the transition. The scale depends on the task. Seen in the game: -1.
 * @param optionB Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function WaypointPlaybackOverrideSpeed(ped: Ped, speed: number, optionA: boolean, blend: number, optionB?: boolean): void;
/**
 * Pauses waypoint playback on the ped.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param optionB Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param optionC Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 */
declare function WaypointPlaybackPause(ped: Ped, optionA?: boolean, optionB?: boolean, optionC?: boolean): void;
/**
 * Resumes playback. An index of -1 keeps the current point. Other indices are clamped to the available points, starting at zero.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param optionA Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param waypointIndex The point to resume from, starting at 0
 * @param optionC Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 */
declare function WaypointPlaybackResume(ped: Ped, optionA: boolean, waypointIndex: number, optionC?: number): void;
/**
 * Starts aiming at a ped during waypoint playback.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetPed Other character serving as the target.
 * @param aimOption Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param aimTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet.
 */
declare function WaypointPlaybackStartAimingAtPed(ped: Ped, targetPed: Ped, aimOption: boolean, aimTuning: number): void;
/**
 * Starts shooting at a point during playback. The fourth argument identifies a firing pattern. Zero uses the ped's pattern or the default burst.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param aimPosition World position used for aiming.
 * @param modeSwitch Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param firingPattern The hash of a firing pattern
 * @param firingTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet.
 */
declare function WaypointPlaybackStartShootingAtCoord(ped: Ped, aimPosition: Place, modeSwitch: boolean, firingPattern: Hash, firingTuning: number): void;
/**
 * Starts shooting at an entity during playback. Pass a firing pattern or zero for the ped's pattern or the default burst.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetEntity Entity used as the target or reference for the action.
 * @param modeSwitch Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param firingPattern The hash of a firing pattern
 * @param firingTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet.
 */
declare function WaypointPlaybackStartShootingAtEntity(ped: Ped, targetEntity: Entity, modeSwitch: boolean, firingPattern: Hash, firingTuning: number): void;
/**
 * Starts shooting at a ped during playback. Use zero for the shooter's firing pattern or the default burst.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetPed Other character serving as the target.
 * @param modeSwitch Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @param firingPattern The hash of a firing pattern
 * @param firingTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet.
 */
declare function WaypointPlaybackStartShootingAtPed(ped: Ped, targetPed: Ped, modeSwitch: boolean, firingPattern: Hash, firingTuning: number): void;
/**
 * Ends aiming or shooting during waypoint playback.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 */
declare function WaypointPlaybackStopAimingOrShooting(ped: Ped): void;
/**
 * Restores the recording's default playback speed for the ped.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 */
declare function WaypointPlaybackUseDefaultSpeed(ped: Ped): void;
/**
 * Widens an unsigned 32-bit integer to 64 bits without changing its value.
 * @param unsignedValue Unsigned 32-bit integer to convert.
 * @returns Widens an unsigned 32-bit integer to 64 bits without changing its value.
 */
declare function WidenUnsignedInteger(unsignedValue: number): number | string;
/**
 * Tests whether a model placed at the given world position would be occluded.
 * @param modelId Model name, or its hash (GetHashKey).
 * @param position World position in metres, ordered x, y, z.
 * @returns True if a model placed at the given world position would be occluded.
 */
declare function WouldEntityBeOccluded(modelId: Hash, position: Place): boolean;
/**
 * Writes an eight-byte value to a type-3 field of an existing script record. The field must belong to that record's schema.
 * @param recordId Live script record identifier.
 * @param fieldIndex Zero-based field index in the record schema. The field type must match the writer. Seen in the game: 4.
 * @param value Eight-byte input. Its encoding is not known yet.
 */
declare function WriteScriptRecordValue64(recordId: number, fieldIndex: number, value: number | string): void;
/**
 * Keeps the low 32 bits of the signed integer and fills the upper 32 bits with zeros.
 * @param signedValue Signed 32-bit integer whose bits are preserved.
 * @returns Keeps the low 32 bits of the signed integer and fills the upper 32 bits with zeros.
 */
declare function ZeroExtendSignedInteger(signedValue: number): number | string;
