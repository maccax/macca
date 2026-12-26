// Made from the same cards as docs/reference: tell us about a mistake in an issue, this file is written again at each version.
/// <reference path="./runtime.d.ts" />

/** Sends an event to a player, or to everyone with -1. */
declare function emitNet(name: string, target: number | string, ...args: any[]): void;
declare function TriggerClientEvent(name: string, target: number | string, ...args: any[]): void;
/** The same for a large message, sent piece by piece: at most `bytesPerSecond`. */
declare function TriggerLatentClientEvent(name: string, target: number | string, bytesPerSecond: number, ...args: any[]): void;
declare function TriggerClientEventNear(name: string, instance: number, x: number, y: number, z: number, radius: number, ...args: any[]): void;
declare function TriggerClientEventInChannel(name: string, instance: number, channel: string, ...args: any[]): void;
declare function getPlayers(): string[];
declare function getPlayerIdentifiers(player: number | string): string[];
/** Asks a web address: `f` gets the status (0: no answer), the text, the headers and the error. */
declare function PerformHttpRequest(url: string, f: (status: number, body: string | null, headers: Record<string, string>, error?: string) => void, method?: string, data?: string, headers?: Record<string, string>, options?: { followLocation?: boolean; timeout?: number }): number;
/** The same, awaited: `[status, body, headers, error]`. */
declare function PerformHttpRequestAwait(url: string, method?: string, data?: string, headers?: Record<string, string>, options?: { followLocation?: boolean; timeout?: number }): Promise<[status: number, body: string | null, headers: Record<string, string>, error?: string]>;
interface FetchAnswer {
  readonly url: string;
  readonly status: number;
  /** A status from 200 to 299. */
  readonly ok: boolean;
  readonly headers: { get(name: string): string | null; has(name: string): boolean; forEach(f: (value: string, name: string) => void): void; entries(): IterableIterator<[string, string]> };
  text(): Promise<string>;
  json(): Promise<any>;
}
/** Asks a web address, as in a browser. Throws when there is no answer. */
declare function fetch(url: string, options?: { method?: string; headers?: Record<string, string>; body?: string; timeout?: number }): Promise<FetchAnswer>;
interface DatabaseAccess {
  /** The rows read. */
  query(sql: string, values?: any): Promise<Record<string, any>[]>;
  /** The first row, or `null`. */
  single(sql: string, values?: any): Promise<Record<string, any> | null>;
  /** How many rows changed: a number. In a table that numbers its rows, an INSERT gives `[changed, id]`. */
  execute(sql: string, values?: any): Promise<number | [changed: number, id: number]>;
  /** All of it, or nothing: `true`, everything is kept; `false`, nothing is. `{ detail: true }` also gives the number of the step that stopped it. */
  transaction(steps: DatabaseStep[]): Promise<boolean>;
  transaction(steps: DatabaseStep[], options: { detail: true }): Promise<[done: boolean, step?: number]>;
  /** An empty value. In JavaScript, `null` in the values does the same. */
  readonly null: unknown;
}
/** One write. `changes`: how many rows it must change; any other number undoes everything. */
type DatabaseStep = [sql: string, values?: any[]] | { sql: string; values?: any[]; changes?: number };
/** The server's own database. */
declare const Database: DatabaseAccess;
/** The file of this resource. */
declare const Sqlite: DatabaseAccess;

/**
 * Activates physics for the supplied entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function ActivatePhysics(entity: Entity): boolean;
/**
 * Puts a player on a voice channel, like a radio: they hear those who talk on it, wherever they are on the map.
 * @param player ID of the player on the server.
 * @param channel The channel: a number (911, 101.5) or a name ("police"). 911 and "911" are the same one.
 * @param canTalk true by default
 * @returns done (boolean) - false: the player is not connected, or this server has no voice chat.
 */
declare function AddPlayerToVoiceChannel(player: number | string, channel: number | string, canTalk?: boolean): boolean;
/**
 * Marks the current event as cancelled.
 */
declare function CancelEvent(): void;
/**
 * Clears blood damage from the ped's appearance.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function ClearPedBloodDamage(ped: Ped): boolean;
/**
 * Clears the ped's secondary task.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function ClearPedSecondaryTask(ped: Ped): boolean;
/**
 * Cancels the ped's current tasks.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param clearOption Enables an additional cancellation path. The subset of behaviours affected is not confirmed yet. Accepts true or false.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function ClearPedTasks(ped: Ped, clearOption?: boolean): boolean;
/**
 * Interrupts the ped's current tasks immediately.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param clearOption Enables an additional cancellation path. The subset of behaviours affected is not confirmed yet. Accepts true or false.
 * @param immediateOption Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function ClearPedTasksImmediately(ped: Ped, clearOption?: boolean, immediateOption?: boolean): boolean;
/**
 * Clears the local character's wanted level.
 * @param playerPed Ped controlled by the player. Obtain it with PlayerPedId().
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function ClearPlayerWantedLevel(playerPed: Ped): boolean;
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
 * Creates a vehicle on the server, that belongs to no one until a player drives it.
 * @param model Model name or its hash.
 * @param vehicleType Accepted for compatibility: the kind of vehicle comes from its model.
 * @param x X world coordinate. A vector3 can replace x, y and z.
 * @param y Y world coordinate.
 * @param z Z world coordinate, close to the ground.
 * @param heading Heading in degrees. Default is 0.
 * @returns The vehicle; an error when the model is not a vehicle.
 */
declare function CreateVehicleServerSetter(model: Hash, vehicleType: string, x: number, y: number, z: number, heading?: number): Vehicle;
/**
 * Removes an entity created by a resource: a character, a vehicle or an object, each by the game's own path. Never the player's character.
 * @param entity The entity to remove. The layer passes it by reference, as the game expects.
 * @returns true when it was removed, false for a passer-by of the population or a number it does not know.
 */
declare function DeleteEntity(entity: Entity): boolean;
/**
 * Removes an object from the world.
 * @param object The object to remove.
 * @returns true when it was removed, false for a passer-by of the population or a number it does not know.
 */
declare function DeleteObject(object: Prop): boolean;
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
 * @returns true when it was removed, false for a passer-by of the population or a number it does not know.
 */
declare function DeleteVehicle(vehicle: Vehicle): boolean;
/**
 * Checks whether the reference still identifies an entity in the world.
 * @param entity World entity to inspect or modify.
 * @returns true if the reference still identifies an entity in the world, otherwise false.
 */
declare function DoesEntityExist(entity: Entity): boolean;
/**
 * Checks whether a server ID belongs to a known player.
 * @param serverId ID of the player on the server. Server-side lookups also accept a decimal string.
 * @returns true for a known player.
 */
declare function DoesPlayerExist(serverId: number | string): boolean;
/**
 * Disconnects the specified player and supplies the reason.
 * @param serverId ID of the player on the server. Server-side lookups also accept a decimal string.
 * @param reason Disconnection message. Omit for the server's default message.
 */
declare function DropPlayer(serverId: number | string, reason?: string): void;
/**
 * Releases the key iterator's resources.
 * @param handle Key search handle returned by StartFindKvp.
 */
declare function EndFindKvp(handle: number): void;
/**
 * Runs a command line through the command dispatcher.
 * @param commandLine Command name followed by its arguments as a single string.
 */
declare function ExecuteCommand(commandLine: string): void;
/**
 * Reads the next matching resource key.
 * @param handle Key search handle returned by StartFindKvp.
 * @returns Key or nil when the iterator is exhausted.
 */
declare function FindKvp(handle: number): string | null;
/**
 * Accepts a flush request. Stored writes already use the same persistence path.
 */
declare function FlushResourceKvp(): void;
/**
 * Freezes the entity at its current position or releases it to move again.
 * @param entity Current handle of the world entity to inspect or change.
 * @param frozen True freezes the position. False releases the freeze. Seen in the game: 1, 0.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function FreezeEntityPosition(entity: Entity, frozen: boolean): boolean;
/**
 * Lists the objects that the scripts of the server created (CreateObject).
 * @returns The objects of the server, as a list.
 */
declare function GetAllObjects(): Prop[];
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
 * Lists the places of the body where the game puts a piece (clothes, haircut, colour, makeup, tattoo), under its own names.
 * @returns The names of the slots, indexed from 1: hair, hairColor, beard, makeupLipstick, tattooArmUprLt, hats, tShirts, shoes...
 */
declare function GetClothesSlots(): string[];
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
 * Returns the name of the resource running the script.
 * @returns Current resource name.
 */
declare function GetCurrentResourceName(): string;
/**
 * Returns the attachment parent, or 0 if there is no resolved parent.
 * @param child Handle of the entity mounted on the parent.
 * @returns The attachment parent, or 0 if there is no resolved parent.
 */
declare function GetEntityAttachedTo(child: Entity): Entity;
/**
 * Reads an entity's world position, optionally resolving an associated object.
 * @param entity World entity to inspect or modify.
 * @param useEntity true reads the requested entity, false can select an associated object. Default is true.
 * @returns World coordinates in x, y, z order. A reference that does not exist gives a zero vector.
 */
declare function GetEntityCoords(entity: Entity, useEntity?: boolean): Vector3;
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
 * Returns the entity's full 64-bit model identifier.
 * @param entity World entity to inspect or modify.
 * @returns The model's hash, like GetHashKey: `GetEntityModel(entity) == GetHashKey('akane')`. A model without a known name gives its 64-bit identity as text ('0x...'). 0 without an entity.
 */
declare function GetEntityModel(entity: Entity): number | string;
/**
 * Gives what becomes of an entity when no one is left to simulate it.
 * @param entity A ped, a vehicle or an object.
 * @returns The mode, 0 to 2.
 */
declare function GetEntityOrphanMode(entity: Entity): number;
/**
 * Tells where an entity comes from.
 * @param entity A ped, a vehicle or an object.
 * @returns 7: created by a script. 5: the traffic and the passers-by. 0: a player, or no entity.
 */
declare function GetEntityPopulationType(entity: Entity): number;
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
 * Returns the entity class code, with 0 when it does not exist or is of another kind, 1 for a ped and 2 for a vehicle.
 * @param entity World entity to inspect or modify.
 * @returns The entity class code, with 0 when it does not exist or is of another kind, 1 for a ped and 2 for a vehicle.
 */
declare function GetEntityType(entity: Entity): number;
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
 * Computes the case-insensitive 32-bit JOAAT of a name or converts an integer to its signed low 32 bits.
 * @param name Name to hash or integer hash to normalize.
 * @returns Signed 32-bit hash. Unsupported input returns 0.
 */
declare function GetHashKey(name: number | string): number;
/**
 * Looks up the resource responsible for the current cross-resource call.
 * @returns Calling resource name or nil outside that context.
 */
declare function GetInvokingResource(): string | null;
/**
 * Tells which version of Macca runs the script, to use a novelty only where it exists.
 * @returns The version of Macca on this side, such as '0.4.1'.
 */
declare function GetMaccaVersion(): string;
/**
 * Lists the outfits a character can wear. Give any of them to SetPedOutfit.
 * @param model A character or animal model, its name or its hash.
 * @returns Array starting at 1, in the order of the game: the name of each outfit ("outfit_01"), or its hash (signed 32-bit) when the name is unknown. Empty for a model the list does not know.
 */
declare function GetModelOutfits(model: Hash): (number | string)[];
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
 * Counts identifiers associated with one player.
 * @param serverId ID of the player on the server. Server-side lookups also accept a decimal string.
 * @returns Identifier count, or 0 for an unknown player.
 */
declare function GetNumPlayerIdentifiers(serverId: number | string): number;
/**
 * Counts connected players.
 * @returns Number of players available for index lookup.
 */
declare function GetNumPlayerIndices(): number;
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
 * Returns the ped occupying the selected seat, or 0 if it is empty.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param seatIndex Seat number. -1 selects the driver, passenger indices start at 0.
 * @returns The ped occupying the selected seat, or 0 if it is empty.
 */
declare function GetPedInVehicleSeat(vehicle: Vehicle, seatIndex: number): Ped;
/**
 * Gives the last position received of the vehicle a player drives, with the time it was captured.
 * @param playerId ID of the player on the server.
 * @returns The vehicle, its position, when the driver's game captured it (microseconds of the network clock), the mandate it belongs to, and its number in that mandate. nil when they do not drive, or as for GetPlayerPoseSample.
 */
declare function GetPlayerDriverSample(playerId: number | string): [Vehicle | null, Vector3, number, number, number];
/**
 * Gives the IP address of a player.
 * @param serverId ID of the player on the server. Server-side lookups also accept a decimal string.
 * @returns Their IP address, without the port, or nil when they are not connected.
 */
declare function GetPlayerEndpoint(serverId: number | string): string | null;
/**
 * Looks up a connected player by zero-based list position.
 * @param index Zero-based position in the requested list.
 * @returns Server ID as a decimal string, or nil outside the list.
 */
declare function GetPlayerFromIndex(index: number): string | null;
/**
 * Finds the player of a state.
 * @param stateName The name of a state: 'player:3', 'entity:16777223' or 'global'.
 * @returns On the server, their number, or 0. On the client, their index, or -1 when they are not in your world.
 */
declare function GetPlayerFromStateBagName(stateName: string): number;
/**
 * Reads one identifier in the player's list.
 * @param serverId ID of the player on the server. Server-side lookups also accept a decimal string.
 * @param index Zero-based position in the requested list. Default is 0.
 * @returns Identifier string, or nil if unavailable.
 */
declare function GetPlayerIdentifier(serverId: number | string, index?: number): string | null;
/**
 * Finds the first player identifier whose prefix matches the requested type.
 * @param serverId ID of the player on the server. Server-side lookups also accept a decimal string.
 * @param idType Identifier prefix without the colon, for example "license".
 * @returns First matching identifier, or nil.
 */
declare function GetPlayerIdentifierByType(serverId: number | string, idType: string): string | null;
/**
 * Lists all identifiers associated with a player.
 * @param serverId ID of the player on the server. Server-side lookups also accept a decimal string.
 * @returns Array of identifier strings, empty for an unknown player.
 */
declare function GetPlayerIdentifiers(serverId: number | string): string[];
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
 * Gives the latency of a player.
 * @param playerId ID of the player on the server.
 * @returns The round trip of the network to this player, in milliseconds, 1 at least; 0 when it is not known (a player who is not connected or is coming back, a game without a server).
 */
declare function GetPlayerPing(playerId: number | string): number;
/**
 * Gives the last position received from a player with the time it was captured, in one read.
 * @param playerId ID of the player on the server.
 * @returns The position, when the player's game captured it (microseconds of the network clock), the life it belongs to, its number in that life, and true when they were alive. nil when nothing recent is known, or while the player changes instance.
 */
declare function GetPlayerPoseSample(playerId: number | string): [Vector3 | null, number, number, number, boolean];
/**
 * Gives the instance a player is in.
 * @param playerId ID of the player on the server.
 * @returns The instance, 0 for a player who is not connected.
 */
declare function GetPlayerRoutingBucket(playerId: number | string): number;
/**
 * Lists the voice channels of a player.
 * @param player ID of the player on the server.
 * @returns channels (table[]) - One table per channel: `channel` (as you gave it), `canTalk`, and `active` for the one of their radio key.
 */
declare function GetPlayerVoiceChannels(player: number | string): any[];
/**
 * Lists server IDs of connected players.
 * @returns Array of IDs encoded as decimal strings.
 */
declare function GetPlayers(): string[];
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
 * Tells whether what this resource stored is on the disk, without waiting.
 * @returns saved: on the disk. pending: about to be written. failed: the last write failed, it is tried again. unreadable: the file of the resource cannot be read, nothing is written over it. memory: this store is kept in memory only.
 */
declare function GetResourceKvpStatus(): string;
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
 * Reads the server tick from the current network time sample.
 * @returns Server tick number, or nil before synchronization.
 */
declare function GetServerTick(): number | null;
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
 * Reads the plate of a vehicle.
 * @param vehicle The vehicle.
 * @returns The plate, without the spaces around it.
 */
declare function GetVehicleNumberPlateText(vehicle: Vehicle): string;
/**
 * Returns the vehicle occupied by the ped or found through its transport task, or 0 on foot without a target.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param includeTarget true also searches the ped's transport task target if it has no current vehicle. Default is false.
 * @returns The vehicle occupied by the ped or found through its transport task, or 0 on foot without a target.
 */
declare function GetVehiclePedIsUsing(ped: Ped, includeTarget?: boolean): Vehicle;
/**
 * Lists the players who are on a voice channel.
 * @param channel The channel: a number (911, 101.5) or a name ("police"). 911 and "911" are the same one.
 * @returns players (integer[]) - Their IDs on the server.
 */
declare function GetVoiceChannelPlayers(channel: number | string): number[];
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
 * Tells whether a player has a right given in the .cfg files.
 * @param playerId ID of the player on the server.
 * @param object The right to check: a name of your own, or command.<name> for a command.
 * @returns true when an add_ace of the server allows it to this player or to one of their groups.
 */
declare function IsPlayerAceAllowed(playerId: number | string, object: string): boolean;
/**
 * Tells whether a script silenced a player.
 * @param player ID of the player on the server.
 * @returns muted (boolean) - true when a script silenced them.
 */
declare function IsPlayerVoiceMuted(player: number | string): boolean;
/**
 * Tells whether a group has a right, without any player.
 * @param principal A group or an identity, as in add_ace: group.admin, identifier.macca:...
 * @param object The right to check.
 * @returns true when it is allowed to this principal or to one of its parents.
 */
declare function IsPrincipalAceAllowed(principal: string, object: string): boolean;
/**
 * Subscribes a connected player to a named channel.
 * @param serverId ID of the player on the server. Server-side lookups also accept a decimal string.
 * @param channel Nonempty channel name of at most 64 bytes.
 * @returns true if membership changed. An absent player raises an error.
 */
declare function JoinPlayerChannel(serverId: number | string, channel: string): boolean;
/**
 * Unsubscribes a connected player from a channel.
 * @param serverId ID of the player on the server. Server-side lookups also accept a decimal string.
 * @param channel Nonempty channel name of at most 64 bytes.
 * @returns true if membership changed. An absent player raises an error.
 */
declare function LeavePlayerChannel(serverId: number | string, channel: string): boolean;
/**
 * Reads a file inside a resource. Client reads require inclusion in the manifest's files list.
 * @param resourceName Registered resource name, such as GetCurrentResourceName().
 * @param fileName File path relative to the named resource. It must stay inside that resource.
 * @returns File contents as a byte string, or nil if unavailable. The size limit is 64 MiB.
 */
declare function LoadResourceFile(resourceName: string, fileName: string): string | null;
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
 * Gives the player who simulates an entity.
 * @param entity A ped, a vehicle or an object.
 * @returns Client: the index of the player, as in GetActivePlayers. Server: their server ID. -1: no one.
 */
declare function NetworkGetEntityOwner(entity: Entity): number;
/**
 * Gives the player whose script created an entity, whoever simulates it now.
 * @param entity A ped, a vehicle or an object.
 * @returns The server ID of the player, or -1.
 */
declare function NetworkGetFirstEntityOwner(entity: Entity): number;
/**
 * Gives the number of an entity that is the same on the server and for every player.
 * @param entity A ped or a vehicle.
 * @returns The network ID, or 0 when the entity only exists in your game.
 */
declare function NetworkGetNetworkIdFromEntity(entity: Entity): number;
/**
 * Gives the network ID of an object: the same number for every player.
 * @param object The object.
 * @returns Its network ID, or 0 when only your game has it.
 */
declare function ObjToNet(object: Prop): number;
/**
 * Gives the network ID of a ped: the same number for every player.
 * @param ped The ped.
 * @returns Its network ID, or 0 when only your game has it.
 */
declare function PedToNet(ped: Ped): number;
/**
 * Takes a player off a voice channel, or off all of them.
 * @param player ID of the player on the server.
 * @param channel The channel. Without it: all of them.
 * @returns done (boolean) - false: the player is not connected, or this server has no voice chat.
 */
declare function RemovePlayerFromVoiceChannel(player: number | string, channel?: number | string): boolean;
/**
 * Stops watching a state.
 * @param cookie The number given by AddStateBagChangeHandler.
 */
declare function RemoveStateBagChangeHandler(cookie: number): void;
/**
 * Removes the maximum pace set by SetPedMaxMoveBlendRatio: the ped moves at the pace of its tasks again.
 * @param ped Handle of the target ped.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function ResetPedMaxMoveBlendRatio(ped: Ped): boolean;
/**
 * Brings a dead ped back to life, where it lies. On the player, the red screen goes and the game no longer takes them elsewhere.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function ResurrectPed(ped: Ped): boolean;
/**
 * Writes data to a file inside the specified resource, creating parent directories as needed.
 * @param resourceName Registered resource name, such as GetCurrentResourceName().
 * @param fileName File path relative to the named resource. It must stay inside that resource.
 * @param data Bytes to write as a Lua string.
 * @param length Maximum bytes to write. -1 or omission writes the entire string. At most the length of data is written. Default is -1.
 * @returns true if written, false on a failed write. Maximum 64 MiB per call.
 */
declare function SaveResourceFile(resourceName: string, fileName: string, data: string, length?: number): boolean;
/**
 * Keeps a ped on the task given by the script: ambient events no longer interrupt it. The setting stays through the next tasks, until it is set to false.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param enabled true blocks reactions to ambient events, false allows them.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetBlockingOfNonTemporaryEvents(ped: Ped, enabled: boolean): boolean;
/**
 * Sets a configuration variable on the server.
 * @param convarName Configuration variable name.
 * @param value Value in the type indicated by the signature.
 */
declare function SetConvar(convarName: string, value: string): void;
/**
 * Sets a convar of the server and sends it to every player, now and when they join.
 * @param convarName Its name.
 * @param value Its value.
 */
declare function SetConvarReplicated(convarName: string, value: string): void;
/**
 * Sets a server variable using the local server-setting path.
 * @param convarName Configuration variable name.
 * @param value Value in the type indicated by the signature.
 */
declare function SetConvarServerInfo(convarName: string, value: string): void;
/**
 * Equips a weapon from the ped's inventory.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param weaponHash Weapon definition name or 32-bit hash from the weapons catalogue.
 * @param equipNow true requests immediate equipping. The weapon must be owned. Default is true.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetCurrentPedWeapon(ped: Ped, weaponHash: Hash, equipNow?: boolean): boolean;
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
 * Sets the entity's opacity.
 * @param entity Current handle of the world entity to inspect or change.
 * @param alpha Opacity, from 0 (invisible) to 255 (opaque).
 * @param alphaOption Pass false. With true, a vehicle disappears whatever the opacity.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetEntityAlpha(entity: Entity, alpha: number, alphaOption?: boolean): boolean;
/**
 * Enables or disables damage to the entity.
 * @param entity World entity to inspect or modify.
 * @param canBeDamaged true permits damage, false suppresses it.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetEntityCanBeDamaged(entity: Entity, canBeDamaged: boolean): boolean;
/**
 * Changes collision handling for the entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @param collisionEnabled True enables collision handling. False disables it. Seen in the game: 0, 1.
 * @param keepPhysics When disabling collision on an object, true preserves the active physics component. False allows it to be deactivated. Seen in the game: 0.
 * @param completeDisable Chooses the stronger disabling path when collisionEnabled is false. The effect depends on entity class. Seen in the game: 0.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetEntityCollision(entity: Entity, collisionEnabled: boolean, keepPhysics: boolean, completeDisable: boolean): boolean;
/**
 * Moves an entity to a world position, with the bottom of its model at that height (SET_ENTITY_COORDS of the game, four options and a number).
 * @param entity Current handle of the world entity to inspect or change.
 * @param position World position in metres. z is where the bottom of the model goes, not its pivot: see the notes.
 * @param keepTasks true: a ped keeps its gesture, its walk and its order through the move. false, the default, ends them: moved at each frame, it never starts a gesture
 * @param moveOptionB Placement switch forwarded with the move. Its independent effect has not been isolated. Seen in the game: 1, 0.
 * @param moveOptionC Placement switch forwarded with the move. Its independent effect has not been isolated. Seen in the game: 1.
 * @param moveOptionD Placement switch forwarded with the move. Its independent effect has not been isolated. Seen in the game: 1, 0.
 * @param placementValue Additional placement scalar. -1 is used in calls. Its unit and other useful values are not confirmed yet. Seen in the game: -1.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetEntityCoords(entity: Entity, position: Place, keepTasks?: boolean, moveOptionB?: boolean, moveOptionC?: boolean, moveOptionD?: boolean, placementValue?: number): boolean;
/**
 * Moves an entity: its pivot goes exactly to the position given.
 * @param entity Use an existing vehicle, ped or object.
 * @param position Each horizontal coordinate must be strictly between -32768 and 32768. At or below -200, the game can recalculate height from X and Y. A move of more than 20 units can use a different path for a ped.
 * @param keepTasks true: a ped keeps its gesture, its walk and its order through the move. false, the default, ends them: moved at each frame, it never starts a gesture
 * @param optionB true resets several internal states. What it looks like is still to be confirmed.
 * @param optionC true probably makes the orientation of a character match its heading again after the move.
 * @param optionD Leave 0.0: it only counts for a vehicle, with no known effect.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetEntityCoordsNoOffset(entity: Entity, position: Place, keepTasks?: boolean, optionB?: boolean, optionC?: boolean, optionD?: number): boolean;
/**
 * Sets the entity's heading in degrees.
 * @param entity World entity to inspect or modify.
 * @param heading Heading in degrees. One full turn is 360.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetEntityHeading(entity: Entity, heading: number): boolean;
/**
 * Sets an entity's health in hit points.
 * @param entity A character or an object. Vehicles are ignored: see SetVehicleBodyHealth and SetVehicleEngineHealth.
 * @param health The health points wanted, never negative (ignored otherwise). Depending on the character, its maximum limits the request or rises with it.
 * @param sourceEntity Source used only for a decrease handled as damage. Zero leaves the source empty.
 * @param optionA true respects the protection of a character: when it has one, zero is refused and the loss does not count as damage.
 * @param optionB true counts the loss as damage, false sets the health directly. To kill a ped, false: see the notes.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetEntityHealth(entity: Entity, health: number, sourceEntity?: Entity, optionA?: boolean, optionB?: boolean): boolean;
/**
 * Enables or clears invincibility for the entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @param invincible True requests invincibility. False clears the request. Seen in the game: 0, 1.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetEntityInvincible(entity: Entity, invincible: boolean): boolean;
/**
 * Sets the maximum health of a supported entity.
 * @param entity Current handle of the world entity to inspect or change.
 * @param maxHealth Maximum health in hit points. Negative values are ignored.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetEntityMaxHealth(entity: Entity, maxHealth: number): boolean;
/**
 * Chooses what becomes of an entity created by a player's script when no one is left to simulate it.
 * @param entity A ped, a vehicle or an object.
 * @param mode 0 (the default): it stays as long as its creator is connected or someone sees it. 1: it leaves with its creator. 2: it always stays.
 * @returns false when it is not an entity created by a player's script.
 */
declare function SetEntityOrphanMode(entity: Entity, mode: number): boolean;
/**
 * Sets the entity's Euler rotation using the requested rotation order.
 * @param entity World entity to inspect or modify.
 * @param rotation Euler angles in degrees. The z component is heading at rotation order 2.
 * @param rotationOrder Euler order index, 0-5. Use the same order for reading and writing. Order 2 is observed. The axis sequence per index is not confirmed yet. Default is 2.
 * @param checkDead Life-state check flag. true is the observed setting. Its exact effect is not confirmed yet. Default is true.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetEntityRotation(entity: Entity, rotation: Place, rotationOrder?: number, checkDead?: boolean): boolean;
/**
 * Sets the entity's world velocity in metres per second.
 * @param entity Current handle of the world entity to inspect or change.
 * @param velocity World-space velocity along x, y and z in metres per second.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetEntityVelocity(entity: Entity, velocity: Place): boolean;
/**
 * Shows or hides the entity.
 * @param entity World entity to inspect or modify.
 * @param visible true shows the entity, false hides it.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetEntityVisible(entity: Entity, visible: boolean): boolean;
/**
 * Sets the ped's shooting accuracy.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param accuracy Shooting accuracy as an integer from 0 to 100.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetPedAccuracy(ped: Ped, accuracy: number): boolean;
/**
 * Controls whether the ped can enter ragdoll physics.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param enabled true enables the named behaviour or flag. false clears it. Seen in the game: false, true.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetPedCanRagdoll(ped: Ped, enabled: boolean): boolean;
/**
 * Selects the ped's combat ability level.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param abilityLevel Combat ability category. Seen in the game: 2.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetPedCombatAbility(ped: Ped, abilityLevel: number): boolean;
/**
 * Enables or disables one combat behaviour for the ped.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param attributeIndex What it does in a fight, by its number: numbers.md says what 92 of them do, for example 7 (always fights) or 8 (always runs away).
 * @param enabled true enables the stated behaviour, false disables it.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetPedCombatAttributes(ped: Ped, attributeIndex: number, enabled: boolean): boolean;
/**
 * Sets or clears selected flee attributes on the ped.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param fleeMask Flee attributes to change. Only bits 0-10 are used, so the effective mask is 0-2047. Seen in the game: 1, 2, 4, 8, 160, 506.
 * @param enabled true enables the named behaviour or flag. false clears it. Seen in the game: false, true.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetPedFleeAttributes(ped: Ped, fleeMask: number, enabled: boolean): boolean;
/**
 * Places a ped into a vehicle seat at once, without the getting-in animation.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param vehicle Vehicle being tested or entered. Use a current vehicle handle.
 * @param seatIndex -1 selects the driver. Passenger slots start at 0. -2 also occurs, but its selection rule is not known yet. Seen in the game: 0, 1, 2, 3, -1, -2.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetPedIntoVehicle(ped: Ped, vehicle: Vehicle, seatIndex: number): boolean;
/**
 * Controls whether the ped keeps the assigned task after its script ends.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param enabled true enables the stated behaviour, false disables it.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetPedKeepTask(ped: Ped, enabled: boolean): boolean;
/**
 * Sets the ped's maximum health.
 * @param ped Ped being examined or modified. Use a live ped handle.
 * @param healthPoints Maximum health in whole health points.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetPedMaxHealth(ped: Ped, healthPoints: number): boolean;
/**
 * Sets the fastest pace a ped may take, whatever its tasks ask. It stays until ResetPedMaxMoveBlendRatio.
 * @param ped Handle of the target ped.
 * @param ratio Fastest pace allowed, from 0.0 to 3.0 (no limit). Measured on a man of the street: 0.5 gives 1.1 metres per second, 1.0 1.8 (a walk), 1.5 2.3, 2.0 5.7 (a run), 2.5 6.4 and 3.0 7.1. A ped that already runs takes about two seconds to slow down.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetPedMaxMoveBlendRatio(ped: Ped, ratio: number): boolean;
/**
 * Assigns a relationship group to the ped.
 * @param ped Ped to act on or inspect. Use a current world ped handle.
 * @param groupHash Relationship group name or hash, e.g. "rel_player_ally".
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetPedRelationshipGroupHash(ped: Ped, groupHash: Hash): boolean;
/**
 * Moves a player to an instance: they see and hear only the players and the entities of the same one.
 * @param playerId ID of the player on the server.
 * @param bucket The instance, 0 to 4294967295. Everyone starts in 0.
 * @returns No return value. An error for a player who is not connected.
 */
declare function SetPlayerRoutingBucket(playerId: number | string, bucket: number): void;
/**
 * Puts a player in a call: all those of the same call hear each other, like on a phone.
 * @param player ID of the player on the server.
 * @param call The call, a number or a name of yours. Without it: they hang up.
 * @returns done (boolean) - false: the player is not connected, or this server has no voice chat.
 */
declare function SetPlayerVoiceCall(player: number | string, call?: number | string): boolean;
/**
 * Chooses the channel the radio key of a player talks on. They keep listening to the others.
 * @param player ID of the player on the server.
 * @param channel The channel: a number (911, 101.5) or a name ("police"). 911 and "911" are the same one.
 * @returns done (boolean) - false: the player is not on this channel, or may only listen to it.
 */
declare function SetPlayerVoiceChannel(player: number | string, channel: number | string): boolean;
/**
 * Silences a player for everyone, near, on the radio and in calls.
 * @param player ID of the player on the server.
 * @param muted true by default: nobody hears them any more. false gives them their voice back.
 * @returns done (boolean) - false: the player is not connected, or this server has no voice chat.
 */
declare function SetPlayerVoiceMuted(player: number | string, muted?: boolean): boolean;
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
 * Opens or closes, in one instance, the creation of shared entities by the scripts of the players.
 * @param bucket An instance, 0 by default.
 * @param mode 'inactive': the scripts of the players can create shared entities. 'relaxed' or 'strict': only the server can.
 */
declare function SetRoutingBucketEntityLockdownMode(bucket: number, mode: string): void;
/**
 * Writes a value of a state by its name.
 * @param stateName The name of a state: 'player:3', 'entity:16777223' or 'global'.
 * @param key The key.
 * @param value The value
 * @param replicated true for everyone, false for this side only.
 */
declare function SetStateBagValue(stateName: string, key: string, value: any, replicated: boolean): void;
/**
 * Sets bodywork condition as a fraction of full health.
 * @param vehicle Vehicle whose body condition should change.
 * @param bodyHealth Relative body health. Use 1 to request an undamaged body. The reading can differ from the requested value.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetVehicleBodyHealth(vehicle: Vehicle, bodyHealth: number): boolean;
/**
 * Sets the amount of dirt on the vehicle.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param dirtLevel Dirt fraction, 0.0 clean through 1.0 dirty. Values are clamped.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetVehicleDirtLevel(vehicle: Vehicle, dirtLevel: number): boolean;
/**
 * Opens one of the vehicle's doors.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param doorIndex The door, by its number: numbers.md has them all. 0 is the front left one
 * @param loose Loose-door option. false is used for normal opening. The effect of true is not confirmed yet.
 * @param instantly true requests an immediate change, false allows the normal transition.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetVehicleDoorOpen(vehicle: Vehicle, doorIndex: number, loose: boolean, instantly: boolean): boolean;
/**
 * Closes one vehicle door.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param doorIndex Door fitted on this model. Index 0 is the front left door. Indices 0-5 are commonly used.
 * @param instantly true requests an immediate change, false allows the normal transition.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetVehicleDoorShut(vehicle: Vehicle, doorIndex: number, instantly: boolean): boolean;
/**
 * Changes the lock state of the vehicle's doors.
 * @param vehicle Use an existing vehicle with a door component.
 * @param lockStatus The lock code, 0 to 20 (others are ignored). 1 unlocks
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetVehicleDoorsLocked(vehicle: Vehicle, lockStatus: number): boolean;
/**
 * Sets engine condition as a fraction of full health.
 * @param vehicle Vehicle whose engine parts should be updated.
 * @param engineHealth Relative engine health. Use 1 for undamaged and 0 for full damage on the normal scale. Stay between 0 and 1.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetVehicleEngineHealth(vehicle: Vehicle, engineHealth: number): boolean;
/**
 * Starts or stops the engine and controls automatic restart.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param on true starts the engine, false stops it.
 * @param instantly true requests an immediate change, false allows the normal transition.
 * @param disableAutoStart true prevents automatic restart.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetVehicleEngineOn(vehicle: Vehicle, on: boolean, instantly: boolean, disableAutoStart: boolean): boolean;
/**
 * Repairs the vehicle's engine and bodywork.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetVehicleFixed(vehicle: Vehicle): boolean;
/**
 * Sets speed along the vehicle's forward axis. Zero stops it.
 * @param vehicle Vehicle to inspect or modify. Use an existing vehicle handle.
 * @param speed Forward speed in metres per second. 0 stops the vehicle.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetVehicleForwardSpeed(vehicle: Vehicle, speed: number): boolean;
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
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetVehicleOnGroundProperly(vehicle: Vehicle): boolean;
/**
 * Sets the vehicle's undriveable state.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param disabled Suppresses the behaviour described here. Accepts true or false.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function SetVehicleUndriveable(vehicle: Vehicle, disabled: boolean): boolean;
/**
 * Opens an iterator over resource keys beginning with a prefix.
 * @param prefix Prefix for the keys to enumerate. An empty string matches every key.
 * @returns Iterator handle for FindKvp and EndFindKvp.
 */
declare function StartFindKvp(prefix: string): number;
/**
 * Starts a resource, on the server and for every player.
 * @param resourceName Name of a resource in the resources folder.
 * @returns True when the resource runs after the call, false when it could not start.
 */
declare function StartResource(resourceName: string): boolean;
/**
 * Tells whether a state has a key.
 * @param stateName The name of a state: 'player:3', 'entity:16777223' or 'global'.
 * @param key The key.
 * @returns true when the state has this key.
 */
declare function StateBagHasKey(stateName: string, key: string): boolean;
/**
 * Stops a resource, on the server and for every player.
 * @param resourceName Name of a running resource, its own included.
 * @returns True when it was running, false otherwise.
 */
declare function StopResource(resourceName: string): boolean;
/**
 * Assigns the ped a combat task against another ped.
 * @param ped Ped assigned to combat. Zero can add the task to an open sequence.
 * @param targetPed The target must be an existing ped.
 * @param combatFlags A mask: the task keeps bits 0 to 27 and ignores the others. What each bit does is still unknown: leave 0, the base setting.
 * @param secondaryFlags A mask that guides the choice of the combat mode. Partly understood: 1 suggests a fallback mode
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function TaskCombatPed(ped: Ped, targetPed: Ped, combatFlags?: number, secondaryFlags?: number): boolean;
/**
 * Tells the ped to cower.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param durationMs Duration of the requested state or action, in milliseconds. Seen in the game: -1.
 * @param targetEntity Entity used as the target or reference for the action.
 * @param mode Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function TaskCower(ped: Ped, durationMs: number, targetEntity: Entity, mode: number): boolean;
/**
 * Tells the ped to enter the vehicle at the requested seat.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param timeoutMs Time allowed to complete the action, in milliseconds. Seen in the game: -1, 20000.
 * @param seatIndex Seat relative to the driver. -1 selects the driver and 0 the first passenger. Available seats depend on the model.
 * @param moveBlendRatio Unitless locomotion blend value used to choose or request a gait. Seen in the game: 1.5.
 * @param enterFlags How to get in: add the numbers of numbers.md together. 1 resumes an interrupted entry. 4 pulls the occupant out whatever their relationship to the ped (seen in game: without it, the ped waits at the door).
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function TaskEnterVehicle(ped: Ped, vehicle: Vehicle, timeoutMs: number, seatIndex: number, moveBlendRatio: number, enterFlags: number): boolean;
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
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function TaskFollowToOffsetOfEntity(ped: Ped, targetEntity: Entity, offset: Place, moveBlendRatio: number, timeoutMs: number, stopDistance: number, modeSwitch: boolean, followOption?: boolean): boolean;
/**
 * Sends a ped to a place, on foot or by car: the game chooses.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param destination World position to reach, in x, y, z order.
 * @param moveBlendRatio How fast on foot: 1.0 walks, 3.0 runs.
 * @param vehicle The car to take. 0: the ped picks one itself, if it finds any.
 * @param drivingStyle 32-bit combination of driving behaviour flags. Individual bits are only partly understood. Seen in the game: 1065091.
 * @param range Range setting for this task. Special negative values may be task-specific. Seen in the game: -1.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function TaskGoToCoordAnyMeans(ped: Ped, destination: Place, moveBlendRatio: number, vehicle: Vehicle, drivingStyle?: number, range?: number): boolean;
/**
 * Moves the ped towards an entity until it reaches the stopping distance or the time runs out.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetEntity Entity used as the target or reference for the action.
 * @param durationMs Duration of the requested state or action, in milliseconds. Seen in the game: 20000, -1, 8000, 4000.
 * @param stopDistance Distance from the destination at which to stop. Seen in the game: 0.5, 3, 0, 4, 0.2, 1.0.
 * @param moveBlendRatio Unitless locomotion blend value used to choose or request a gait. Seen in the game: 0.25, 1.0, 1.5, 1.02.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function TaskGoToEntity(ped: Ped, targetEntity: Entity, durationMs: number, stopDistance: number, moveBlendRatio: number): boolean;
/**
 * Asks the ped to raise their hands. At creation, values over 20,000 ms and -1 become 20,000 ms. Other nonpositive values are rejected.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param durationMs Duration of the requested state or action, in milliseconds.
 * @param targetPed Other character serving as the target.
 * @param mode Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 * @param optionA Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function TaskHandsUp(ped: Ped, durationMs: number, targetPed: Ped, mode: number, optionA?: number): boolean;
/**
 * Tells the ped to leave its current vehicle.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param delayMs Delay associated with the exit request, in milliseconds. Seen in the game: 0.
 * @param exitFlags Option bits for this operation. The effect of each bit is not confirmed yet. Seen in the game: 0, 80, 1, 528, 8257, 33024, 67108929.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function TaskLeaveAnyVehicle(ped: Ped, delayMs: number, exitFlags: number): boolean;
/**
 * Keeps the ped standing still for the requested time.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param durationMs Positive duration in milliseconds, or -1 to stand indefinitely. Seen in the game: -1, 10, 1000, 2000, 5000, 5500.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function TaskStandStill(ped: Ped, durationMs: number): boolean;
/**
 * Turns the ped to face a world position.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param position World position in x, y, z order.
 * @param durationMs Duration of the requested state or action, in milliseconds. Seen in the game: 0, 3000.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function TaskTurnPedToFaceCoord(ped: Ped, position: Place, durationMs: number): boolean;
/**
 * Makes the ped turn towards an entity.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param targetEntity Entity used as the target or reference for the action.
 * @param durationMs Duration of the requested state or action, in milliseconds.
 * @param turnTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet. Seen in the game: -1.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function TaskTurnPedToFaceEntity(ped: Ped, targetEntity: Entity, durationMs: number, turnTuning: number): boolean;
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
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function TaskVehicleDriveToCoord(ped: Ped, vehicle: Vehicle, destination: Place, speed: number, mode: number, drivingStyle: number, stopDistance: number, approachDistance: number): boolean;
/**
 * Assigns the driver a free-roaming driving task.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param vehicle Vehicle to inspect or act on. Use the actual vehicle handle.
 * @param speed Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command. Common observed values include 16, 50, 90, 60, 100, 3.5, 10, 35.
 * @param drivingStyle How to drive: add the numbers of numbers.md together, for example 1 (stops for cars) + 128 (stops at the lights).
 * @param driveOption Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function TaskVehicleDriveWander(ped: Ped, vehicle: Vehicle, speed: number, drivingStyle: number, driveOption?: boolean): boolean;
/**
 * Directs the ped to wander within an area.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param position World position in x, y, z order.
 * @param radius Radius of the relevant area in metres.
 * @param wanderTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet.
 * @param pauseTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet.
 * @param wanderOption Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function TaskWanderInArea(ped: Ped, position: Place, radius: number, wanderTuning: number, pauseTuning: number, wanderOption?: boolean): boolean;
/**
 * Lets the ped wander using its standard wander task.
 * @param ped Character receiving the order or being queried. Use a live ped handle.
 * @param wanderTuning Numeric tuning value for this action. Its unit and limits are not confirmed yet. Seen in the game: 40000.
 * @param wanderFlags Option bits for this operation. The effect of each bit is not confirmed yet. Seen in the game: 0, 1.
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function TaskWanderStandard(ped: Ped, wanderTuning: number, wanderFlags: number): boolean;
/**
 * Assigns a task that places the ped in a vehicle seat.
 * @param ped Existing ped to place in the vehicle. Check the result after the task.
 * @param vehicle Existing vehicle with usable seats.
 * @param seatIndex -1 for the driver, when the seat is free
 * @returns true when the request was sent to the game that simulates it, false when nobody does.
 */
declare function TaskWarpPedIntoVehicle(ped: Ped, vehicle: Vehicle, seatIndex: number): boolean;
/**
 * Gives the network ID of a vehicle: the same number for every player.
 * @param vehicle The vehicle.
 * @returns Its network ID, or 0 when only your game has it.
 */
declare function VehToNet(vehicle: Vehicle): number;
/**
 * Reads the event cancellation flag.
 * @returns true if marked cancelled.
 */
declare function WasEventCanceled(): boolean;
