name 'macca-example-notices'
author 'Macca'
version '1.0.0'
description "Example: what the team says to the players (announce, warn, planned restarts), shown over the game"

ui_page 'web/index.html'

files {
    'web/index.html',
    'web/style.css',
    'web/texts.js',
    'web/app.js',
}

client_scripts {
    'bootstrap/cl_main.lua',
    'modules/notices/cl_notices.lua',
}
