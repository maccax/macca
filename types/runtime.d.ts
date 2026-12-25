// What Macca gives to a JavaScript file besides the functions of the reference: waiting, events, exports, shared states, places.

/** An entity of the game: a number, good as long as the entity exists. 0: none. */
type Entity = number;
type Ped = Entity;
type Vehicle = Entity;
/** An object (`Object` is already a word of JavaScript). */
type Prop = Entity;
type Cam = number;
type Blip = number;
type Pickup = number;
type Group = number;
type Perschar = number;
type ScenarioPoint = number;
type PropSet = number;
/** A name, or its hash (`GetHashKey`). */
type Hash = string | number;
/** A place, in any of its three forms. */
type Place = Vector3 | [x: number, y: number, z: number] | { x: number; y: number; z: number };

/** Two to four numbers: an array, also read by `.x`, `.y`, `.z`, `.w`. What the game gives as a place is one of these. */
declare class Vector extends Array<number> {
  x: number;
  y: number;
  /** The distance to another place. */
  distance(to: ArrayLike<number>): number;
  /** The same, seen from above. */
  distance2d(to: ArrayLike<number>): number;
  add(other: ArrayLike<number> | number): this;
  sub(other: ArrayLike<number> | number): this;
  mul(by: number): this;
}
declare class Vector2 extends Vector { constructor(x?: number, y?: number); }
declare class Vector3 extends Vector { constructor(x?: number, y?: number, z?: number); z: number; }
declare class Vector4 extends Vector { constructor(x?: number, y?: number, z?: number, w?: number); z: number; w: number; }

/** Goes on after `ms` milliseconds; 0: at the next frame. Always with `await`. */
declare function Wait(ms?: number): Promise<void>;
/** The same as `Wait`. */
declare function Delay(ms?: number): Promise<void>;
/** Runs `f` at every frame. An `async` function finishes before it runs again. Returns what `clearTick` takes. */
declare function setTick(f: () => void | Promise<void>): number;
declare function clearTick(id: number): void;
declare function setTimeout<A extends any[]>(f: (...args: A) => void, ms?: number, ...args: A): number;
declare function setInterval<A extends any[]>(f: (...args: A) => void, ms?: number, ...args: A): number;
declare function setImmediate<A extends any[]>(f: (...args: A) => void, ...args: A): number;
declare function clearTimeout(id: number): void;
declare function clearInterval(id: number): void;
declare function clearImmediate(id: number): void;
declare function queueMicrotask(f: () => void): void;

/** Who sent the event being handled: a player's number on the server, 65535 for the server on the client, `''` for this side. Read it before the first `await`. */
declare const source: number;
interface EventHandler { key: number; name: string; }
/** Listens to an event of this side. */
declare function on(name: string, f: (...args: any[]) => void): EventHandler;
/** Listens to an event that may come from the other side. */
declare function onNet(name: string, f?: (...args: any[]) => void): EventHandler;
/** Fires an event on this side, for every resource. */
declare function emit(name: string, ...args: any[]): void;
declare function addEventListener(name: string, f: (...args: any[]) => void, net?: boolean): EventHandler;
declare function addNetEventListener(name: string, f: (...args: any[]) => void): EventHandler;
/** Stops listening: what `on` returned, or the name and the function. */
declare function removeEventListener(name: string, f: (...args: any[]) => void): void;
declare function removeEventListener(handler: EventHandler): void;
declare function AddEventHandler(name: string, f: (...args: any[]) => void): EventHandler;
declare function RegisterNetEvent(name: string, f?: (...args: any[]) => void): EventHandler;
declare function RegisterServerEvent(name: string, f?: (...args: any[]) => void): EventHandler;
declare function RemoveEventHandler(handler: EventHandler): void;
declare function TriggerEvent(name: string, ...args: any[]): void;
/** `args` holds the words after the name of the command, `raw` the whole line. `source`: the player, 0 for the console. */
declare function RegisterCommand(name: string, f: (source: number, args: string[], raw: string) => void, restricted?: boolean): void;

/**
 * `exports('name', f)` gives a function to the other resources; `exports['a-resource'].name(...)` calls one of theirs.
 * A call answers at once when it can, else with a promise: `await` works for both.
 */
declare const exports: { (name: string, f: (...args: any[]) => any): void } & { readonly [resource: string]: { readonly [name: string]: (...args: any[]) => any } };

/** A shared state: each read gives a copy, each write sends the key. */
type State = { set(key: string, value: any, replicated?: boolean): void } & { [key: string]: any };
/** Written by the server, read by everyone. */
declare const GlobalState: State;
declare function Player(id: number | string): { readonly state: State };
declare function Entity(entity: Entity): { readonly state: State };
declare function AddStateBagChangeHandler(key: string | null, bag: string | null, f: (bag: string, key: string, value: any, from: number, replicated: boolean) => void): number;

interface Console { log(...args: any[]): void; info(...args: any[]): void; debug(...args: any[]): void; warn(...args: any[]): void; error(...args: any[]): void; trace(...args: any[]): void; }
declare const console: Console;
declare function print(...args: any[]): void;

interface ModelEntry { hash: number; model: string; label: string; category: string; family: string; }
/** `language`: "en" or "fr", for the labels; without it, that of the player (English on the server). */
declare function GetModelCatalog(kind: 'vehicles' | 'peds' | 'weapons', language?: string): ModelEntry[];
interface PlaceEntry { name: string; label: string; category: string; coords: Vector3; spots: Vector3[]; }
interface ClothesEntry {
  /** Its name in the game; empty when it has none. */
  model: string;
  /** For a haircut or a hair colour: black, brunette, blonde, grey, bleached or dyed; else empty. */
  color: string;
  /** Empty: for everyone, or unknown. */
  gender: '' | 'male' | 'female';
  /** The second code to give SetPedClothes. */
  state: number;
  /** The first code: one per colour, pattern or level. */
  kits: number[];
  /** The name of each kit, for SetPedClothes; empty when it has none. */
  names: string[];
}
/** The pieces of a slot, by a name of GetClothesSlots. */
declare function GetClothesCatalog(slot: string): ClothesEntry[];
/** The named places of the map, all or those of a category; `language` as above. */
declare function GetPlaceCatalog(category?: 'boats' | 'cars' | 'food' | 'homes' | 'jumps' | 'leisure' | 'nature' | 'others' | 'public' | 'regions' | 'shops' | 'streets' | 'travel' | 'work', language?: string): PlaceEntry[];
interface ParkingSpot { coords: Vector3; heading: number; kind: 'ground' | 'water' | 'air'; }
/** Where the game parks its vehicles, within `radius` metres of a point (50 without it, 1000 at most), closest first. */
declare function GetParkingSpots(coords: Place, radius?: number): ParkingSpot[];
interface WeaponComponent { hash: number; name?: string; label: string; slot: string; original: boolean; needs?: string[]; }
/** The pieces that go on a weapon, by slot, the original one first; one with `needs` only shows when a piece of that list is on the weapon too. `language` as above. */
declare function GetWeaponComponents(weapon: Hash, language?: string): WeaponComponent[];
type FinishZone = 'metalprimary' | 'metalsecondary' | 'metaltertiary' | 'metalinner' | 'syntheticprimary' | 'syntheticsecondary' | 'wood' | 'pattern';
interface WeaponFinishZone { name: FinishZone; label: string; }
/** The parts of a weapon that can be painted; `language` as above. */
declare function GetWeaponFinishZones(weapon: Hash, language?: string): WeaponFinishZone[];
interface WeaponFinish { hash: number; name?: string; label: string; kind: 'color' | 'metal' | 'wood' | 'camouflage'; color?: string; }
/** What goes on one zone of a weapon: give the `hash` with its other pieces. `color`: "#1f1f1f". `language` as above. */
declare function GetWeaponFinishes(weapon: Hash, zone: FinishZone, language?: string): WeaponFinish[];
interface DoorEntry { hash: number; coords: Vector3; kind: 'inside' | 'outside' | 'garage' | 'sliding' | 'barrier' | 'unknown'; pair?: number; layer?: string; }
/** The doors of the map within `radius` metres of a point (50 without it, 1000 at most), closest first; `pair` is the other leaf of the same entrance. */
declare function GetDoors(coords: Place, radius?: number): DoorEntry[];
/** The functions kept under `Macca` in Lua (`Macca.InvokeNative`...); `Citizen` is the same. */
declare const Macca: { readonly [name: string]: any };
declare const Citizen: typeof Macca;
declare const global: typeof globalThis;
