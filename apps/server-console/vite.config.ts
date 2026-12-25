import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { defineConfig, type Plugin } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

/** La page d'exemple, tout dans un seul fichier (`console.html`) : elle s'ouvre d'un double-clic et se montre à quelqu'un. */
const alone: Plugin = {
  name: 'alone',
  writeBundle({ dir = '' }, bundle) {
    const at = (name: string) => readFileSync(join(dir, name), 'utf8');
    let html = at('index.html').replace(/<script[^>]*><\/script>/, '');
    for (const name of Object.keys(bundle)) {
      if (name.endsWith('.css')) html = html.replace(/<link rel="stylesheet"[^>]*>/, () => `<style>${at(name)}</style>`);
      else if (name.endsWith('.js')) html = html.replace('</body>', () => `<script type="module">${at(name).replaceAll('</script', '<\\/script')}</script></body>`);
      else if (name.endsWith('.png')) html = html.replace(`./${name}`, () => `data:image/png;base64,${readFileSync(join(dir, name)).toString('base64')}`);
    }
    writeFileSync(join(dir, 'console.html'), html);
  },
};

/** L'empreinte des sources, à côté de la page : un essai la refait, et refuse une page d'hier (`server/crates/macca-console/src/site.rs`). FNV-1a sur 64 bits, sans les retours chariot. */
const stamp: Plugin = {
  name: 'stamp',
  writeBundle({ dir = '' }) {
    const files = readdirSync('src', { recursive: true, withFileTypes: true }).filter((e) => e.isFile()).map((e) => join(e.parentPath, e.name).replaceAll('\\', '/'));
    let hash = 0xcbf29ce484222325n;
    for (const file of ['index.html', 'package.json', 'vite.config.ts', ...files].sort()) {
      for (const byte of readFileSync(file)) if (byte !== 13) hash = ((hash ^ BigInt(byte)) * 0x100000001b3n) & 0xffffffffffffffffn;
    }
    writeFileSync(join(dir, 'source.txt'), `${hash.toString(16).padStart(16, '0')}\n`);
  },
};

// La console web du serveur. Le programme du serveur porte ces fichiers en lui : des noms fixes, et rien qui vienne d'ailleurs.
// `--mode demo` : la même page, avec un serveur d'exemple (`src/demo.ts`), pour la dessiner sans serveur.
export default defineConfig(({ mode }) => {
  const demo = mode === 'demo';
  return {
    plugins: demo ? [svelte(), alone] : [svelte(), stamp],
    base: './',
    publicDir: false,
    build: {
      outDir: demo ? 'dist-demo' : '../../server/crates/macca-console/page',
      emptyOutDir: true,
      assetsInlineLimit: demo ? 1e6 : 0,
      target: 'es2022',
      rollupOptions: { output: { entryFileNames: '[name].js', chunkFileNames: '[name].js', assetFileNames: '[name][extname]', inlineDynamicImports: demo } },
    },
  };
});
