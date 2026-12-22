# Lua native types / Types des natives Lua

## English

A game native runs in a client script. Its signature gives the arguments in call order. A default written as `enabled: boolean = true` applies when the argument is missing or `nil`. To keep an earlier default while setting a later argument, pass `nil` in that position. Hidden arguments are supplied automatically and consume no Lua argument. An omitted scalar without a declared default is encoded as zero. A function can still require a valid entity, camera or other value to do anything meaningful.

| Signature type | What Lua passes and receives | Lua example |
| --- | --- | --- |
| `Entity`, `Ped`, `Vehicle`, `Group`, `Perschar` (`entite`) | An opaque integer returned for that reference. The same reference gives the same number, and a null reference gives 0. A made-up number can raise an error. A previously returned handle can refer to an entity that has since disappeared. A group or persistent-character record has its own role. | `local ped = PlayerPedId(); local valid = ped ~= 0 and DoesEntityExist(ped)` |
| `vector3` (`vecteur`) | Pass a constructed vector or three consecutive numbers in x, y, z order. The game receives three single-precision components. A result is one vector with .x, .y and .z. An ordinary Lua table of coordinates is rejected. In the three-number form each missing or nil component becomes zero. | `local p = GetEntityCoords(PlayerPedId()); print(p.x, p.y, p.z)` |
| `number` (`reel`) | A finite number within the range of a 32-bit float, rounded to single precision. The result is a Lua number. Units belong to the function. | `local speed = GetEntitySpeed(PlayerPedId()) -- m/s` |
| `integer` (`entier`) | A signed 32-bit integer, -2147483648 to 2147483647. Integral numbers are accepted. Wider integer inputs are narrowed to 32 bits. A signed result can be negative. Camera handles, for example, use this representation. | `local hour = GetClockHours()` |
| `uint32` (`naturel`) | An integer with 32 unsigned bits. The accepted integer input is reduced to its low 32 bits. The result is in 0...4294967295. | `local seconds = GetUnixTimeSeconds()` |
| `boolean` (`bool`) | Pass true or false. Integral numbers also work, with zero false and any other integer true. The result is a Lua boolean. | `local dark = IsScreenFadedOut()` |
| `Hash` (`empreinte`) | Pass a name string to compute its 32-bit JOAAT hash or pass the numeric hash directly. Names ignore ASCII letter case and treat backslashes as slashes. A result is a signed 32-bit integer. A string containing hexadecimal digits is hashed as text. | `local law = GetHashKey("law")` |
| `int64` (`entier64`) | Pass an integral number. The result is read as a signed 64-bit integer. In Luau, numbers use double precision. Beyond 2^53 a number is no longer exact: it is returned as text, and passed the same way: '0x' then up to 16 hexadecimal digits ('0xE527E53C6FD1A159'). A task identifier and an entity handle have different uses. | `local value = "0xE527E53C6FD1A159"` |
| `Model` (`modele`) | A model: its name, or its hash (`GetHashKey`, signed or not). A result is that hash. Its 64-bit identity also works, as text ('0xE527E53C6FD1A159'); a model without a known name is returned that way. | `if GetEntityModel(car) == GetHashKey("akane") then` |
| `string` (`texte`) | Pass a Lua string. A zero byte terminates the text for the game. A text result is a Lua string, or nil if the game supplies no readable text. | `local text = "hello"` |
| `bytes[N]` (`bloc(N)`) | Pass a binary Lua string of at most N bytes. A shorter string is padded on the right with zeros. Longer strings raise an error. N is a positive multiple of eight. The required contents depend on the function. This type occurs only in arguments. | `local eightBytes = string.char(1, 0, 0, 0, 0, 0, 0, 0)` |
| `void` (`rien`) | The function returns zero Lua values. | `SetEntityHeading(PlayerPedId(), 0.0)` |

`Hash` identifies a model, item or other named value according to the parameter. The 64-bit native identifier in the reference identifies the function itself. Keep this identifier as hexadecimal text for lookup. `Citizen.InvokeNative` accepts a registered native name for a regular native. On the game client a matching result marker is needed to retrieve its return value. Experimental entries have catalogue labels only. Using one requires experimental access and a compatible invocation identifier supplied for the running game version.

## Français

Une native du jeu s'appelle depuis un script client. La signature donne les arguments dans l'ordre. Une valeur par défaut telle que `enabled: boolean = true` s'applique si l'argument manque ou vaut `nil`. Pour garder un défaut avant un autre argument fourni, passer `nil` à sa place. La couche remplit les arguments cachés sans consommer de valeur Lua. Un scalaire omis sans défaut déclaré prend la valeur zéro. Selon la fonction, il faut néanmoins une entité, une caméra ou une autre valeur valide pour obtenir un effet.

| Type de la signature | Valeur passée et valeur reçue en Lua | Exemple Lua |
| --- | --- | --- |
| `Entity`, `Ped`, `Vehicle`, `Group`, `Perschar` (`entite`) | Entier opaque obtenu pour cette référence. Une même référence donne le même numéro, une référence nulle donne 0. Un numéro inventé peut lever une erreur. Une entité peut disparaître alors que le script conserve son numéro. Un groupe et une fiche de personnage persistant ont chacun leur propre usage. | `local ped = PlayerPedId(); local existe = ped ~= 0 and DoesEntityExist(ped)` |
| `vector3` (`vecteur`) | Passer un vecteur construit ou trois nombres successifs, dans l'ordre x, y, z. Le jeu reçoit trois composantes en simple précision. Le résultat est un seul vecteur avec .x, .y et .z. Une table Lua ordinaire de coordonnées est refusée. Dans la forme à trois nombres, une composante absente ou nil vaut zéro. | `local p = GetEntityCoords(PlayerPedId()); print(p.x, p.y, p.z)` |
| `number` (`reel`) | Nombre fini représentable en flottant 32 bits, arrondi en simple précision. Le retour est un nombre Lua. L'unité dépend de la fonction. | `local vitesse = GetEntitySpeed(PlayerPedId()) -- m/s` |
| `integer` (`entier`) | Entier 32 bits signé, de -2147483648 à 2147483647. Un nombre entier est accepté. Une entrée plus large est ramenée à 32 bits. Le résultat peut être négatif. Les numéros de caméra utilisent cette représentation. | `local heure = GetClockHours()` |
| `uint32` (`naturel`) | Entier non signé sur 32 bits. La conversion conserve les 32 bits de poids faible de l'entrée. Le retour va de 0 à 4294967295. | `local secondes = GetUnixTimeSeconds()` |
| `boolean` (`bool`) | Passer true ou false. Les nombres entiers sont aussi acceptés, zéro vaut faux et toute autre valeur entière vaut vrai. Le retour est un booléen Lua. | `local noir = IsScreenFadedOut()` |
| `Hash` (`empreinte`) | Passer un nom pour calculer son JOAAT sur 32 bits, ou directement un nombre. Le calcul ignore la casse ASCII et traite les barres obliques inverses comme des barres obliques. Le résultat est un entier signé de 32 bits. Une chaîne de chiffres hexadécimaux est hachée comme du texte. | `local police = GetHashKey("law")` |
| `int64` (`entier64`) | Passer un nombre entier. Le retour se lit en entier 64 bits signé. Les nombres de Luau sont en double précision. Au-delà de 2^53 un nombre n'est plus exact : il revient en texte, et se donne de même : '0x' puis 16 chiffres hexadécimaux au plus ('0xE527E53C6FD1A159'). Un identifiant de tâche et un numéro d'entité ont des usages distincts. | `local value = "0xE527E53C6FD1A159"` |
| `Model` (`modele`) | Un modèle : son nom, ou son empreinte (`GetHashKey`, signée ou non). Le résultat est cette empreinte. Son identité de 64 bits passe aussi, en texte ('0xE527E53C6FD1A159') ; un modèle que rien ne nomme la rend ainsi. | `if GetEntityModel(car) == GetHashKey("akane") then` |
| `string` (`texte`) | Passer une chaîne Lua. Un octet nul termine le texte pour le jeu. Le retour est une chaîne Lua, ou nil si aucun texte lisible n'est fourni. | `local texte = "bonjour"` |
| `bytes[N]` (`bloc(N)`) | Passer une chaîne binaire d'au plus N octets. Les octets manquants à droite valent zéro. Une chaîne trop longue lève une erreur. N est un multiple de huit strictement positif. Le contenu attendu dépend de la fonction. Ce type sert uniquement en entrée. | `local huitOctets = string.char(1, 0, 0, 0, 0, 0, 0, 0)` |
| `void` (`rien`) | La fonction renvoie zéro valeur Lua. | `SetEntityHeading(PlayerPedId(), 0.0)` |

Le type `Hash` désigne un modèle, un objet ou une autre valeur nommée suivant le paramètre. L'empreinte 64 bits de la référence identifie la fonction elle-même. La conserver sous forme hexadécimale pour la recherche. `Citizen.InvokeNative` accepte le nom enregistré d'une native ordinaire. Sur le client du jeu, la lecture du retour demande un marqueur du type correspondant. Les noms des fiches expérimentales servent au catalogue. L'appel demande l'accès expérimental et un identifiant d'appel compatible fourni pour la version du jeu en cours.

## Reading a signature / Lire une signature

| Notation | English | Français |
| --- | --- | --- |
| `Cam` | Integer handle returned by CreateCamera. Use DoesCamExist to check it. | Numéro entier renvoyé par CreateCamera. Le vérifier avec DoesCamExist. |
| `PlayerId` | Player identifier. Client functions use a local index. Server lookups may accept the decimal ID as a string. The row specifies which ID it uses. | Identifiant de joueur. Les fonctions clientes utilisent un indice local. Une recherche côté serveur peut accepter l'identifiant décimal sous forme de chaîne. La fiche indique lequel fournir. |
| `ModelEntry[]`, `ClothesEntry[]`, `string[]`, `Promise[]` | Lua arrays indexed from 1. GetModelCatalog describes the fields of ModelEntry, GetClothesCatalog those of ClothesEntry. | Tableaux Lua indexés à partir de 1. GetModelCatalog décrit les champs de ModelEntry, GetClothesCatalog ceux de ClothesEntry. |
| `T?`, `T1 \| T2`, `...` | A value can be nil, one of the listed types, or a variable number of arguments or results, respectively. Parentheses around return types list multiple Lua results. | Ces notations indiquent respectivement une valeur pouvant être nil, un choix de types ou un nombre variable d'arguments ou de retours. Des types de retour entre parenthèses annoncent plusieurs résultats Lua. |
| `function`, `EventHandler`, `Promise` | A callback, the event registration token, or an object representing a pending or settled result. Call promise methods on the instance, e.g. `p:resolve(42)`. | Fonction de rappel, jeton d'inscription à un événement ou objet représentant un résultat attendu ou déjà obtenu. Appeler les méthodes sur la promesse, par exemple `p:resolve(42)`. |
| `components`, `vector` | Numeric coordinates or vectors accepted by a vector constructor, and a two-, three- or four-component vector, respectively. | Coordonnées numériques ou vecteurs acceptés par un constructeur, puis vecteur à deux, trois ou quatre composantes. |
| `ResultMarker`, `EntityArgument`, `FloatArgument` | Opaque values produced by Citizen helpers for a native invocation. | Valeurs opaques produites par les fonctions Citizen pour l'invocation d'une native. |

For a native vector argument, `vector2(x, y)` supplies a zero z and `vector4(x, y, z, w)` supplies its first three components. An `entier`, `naturel` or `entier64` slot also accepts a Lua boolean, converted to 0 or 1. Named hashes accept names directly. Use `string.pack("<I4I4", low, high)` to preserve two known 32-bit words in an eight-byte binary argument. Packing numbers requires the layout specified for that function.

Pour un argument vecteur d'une native, `vector2(x, y)` fournit un z nul et `vector4(x, y, z, w)` fournit ses trois premières composantes. Un argument `entier`, `naturel` ou `entier64` accepte aussi un booléen Lua, converti en 0 ou 1. Un paramètre de type Hash accepte directement un nom. Pour conserver deux mots connus de 32 bits dans un argument binaire de huit octets, utiliser `string.pack("<I4I4", low, high)`. Le format d'un bloc dépend de la fonction qui le reçoit.

| Declared result / Retour déclaré | Marker for Citizen.InvokeNative / Marqueur |
| --- | --- |
| `entier`, `entier64` | `Citizen.ResultAsInteger()`, `Citizen.ResultAsLong()` respectively / respectivement |
| `reel`, `bool` | `Citizen.ResultAsFloat()`, `Citizen.ResultAsBoolean()` |
| `entite`, `vecteur`, `texte` | `Citizen.ResultAsEntity()`, `Citizen.ResultAsVector()`, `Citizen.ResultAsString()` |
| `rien` | Omit the marker. / Omettre le marqueur. |
| `naturel`, `empreinte` | Use the ordinary named native to retrieve this result. No matching marker is exposed. / Utiliser la native nommée pour lire ce retour. Aucun marqueur correspondant n'est exposé. |

`Citizen.ReturnResultAnyway()` requests a signed 64-bit result. The client checks the marker against the declared type. For example, `Citizen.InvokeNative("PlayerPedId", Citizen.ResultAsEntity())` returns the same ped handle as `PlayerPedId()`.

`Citizen.ReturnResultAnyway()` demande un résultat entier signé de 64 bits. Le client compare le marqueur au type déclaré. Par exemple, `Citizen.InvokeNative("PlayerPedId", Citizen.ResultAsEntity())` renvoie le même numéro de personnage que `PlayerPedId()`.
