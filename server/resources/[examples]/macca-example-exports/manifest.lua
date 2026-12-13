name 'macca-example-exports'
author 'Macca'
version '1.0.0'
description 'Exemple : appeler les exports d’une autre ressource (macca-example-counter)'

client_scripts {
    'bootstrap/cl_main.lua',
    'modules/**/cl_*.lua',
}
