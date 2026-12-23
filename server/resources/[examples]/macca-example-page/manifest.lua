name 'macca-example-page'
author 'Macca'
version '1.0.0'
description "Example: a web page over the game (NUI), with SendNUIMessage and RegisterNUICallback"

ui_page 'web/index.html'

files {
    'web/index.html',
    'web/style.css',
    'web/app.js',
    'web/fonts/*.ttf',
}

client_scripts {
    'bootstrap/cl_main.lua',
}
