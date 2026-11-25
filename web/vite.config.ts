import adapter from '@sveltejs/adapter-static';
import tailwindcss from '@tailwindcss/vite';
import { withPwa } from '@vite-pwa/sveltekit';
import { defineConfig } from 'vite';

// The API server (cargo run -p pennoly-server) listens on 8787 by default.
const api = process.env.PENNOLY_API ?? 'http://127.0.0.1:8787';

export default defineConfig({
	plugins: [
		tailwindcss(),
		...withPwa(
			{
				// Single-page app: the Rust server returns index.html for unknown paths.
				adapter: adapter({ fallback: 'index.html' }),
				alias: { $lib: 'src/lib' },
				// Content-Security-Policy as a <meta> tag, with hashes for SvelteKit's
				// own inline start-up script. Blocks injected scripts, plugins and
				// sending data to other sites. (frame-ancestors comes from the server.)
				csp: {
					mode: 'hash',
					directives: {
						'default-src': ['self'],
						'script-src': ['self'],
						'worker-src': ['self', 'blob:'],
						'style-src': ['self', 'unsafe-inline'],
						'img-src': ['self', 'data:', 'blob:'],
						'media-src': ['self', 'blob:'],
						'font-src': ['self', 'data:'],
						'connect-src': ['self'],
						'frame-src': ['self'],
						'manifest-src': ['self'],
						'object-src': ['none'],
						'base-uri': ['self'],
						'form-action': ['self']
					}
				}
			},
			{
				registerType: 'autoUpdate',
				injectRegister: 'auto',
				manifest: {
					name: 'Pennoly',
					short_name: 'Pennoly',
					description: 'Your family money notebook',
					start_url: '/',
					scope: '/',
					display: 'standalone',
					background_color: '#f5f6fa',
					theme_color: '#4338ca',
					icons: [
						{ src: '/icons/icon-192.png', sizes: '192x192', type: 'image/png' },
						{ src: '/icons/icon-512.png', sizes: '512x512', type: 'image/png' },
						{ src: '/icons/maskable-512.png', sizes: '512x512', type: 'image/png', purpose: 'maskable' }
					]
				},
				kit: { adapterFallback: 'index.html', spa: true },
				generateSW: {
					globPatterns: ['client/**/*.{js,css,ico,png,svg,webmanifest,woff,woff2}'],
					// There are no prerendered pages in this single-page app.
					globStrict: false,
					navigateFallbackDenylist: [/^\/api\//]
				},
				devOptions: { enabled: false }
			}
		)
	],
	server: {
		port: 5273,
		strictPort: true,
		proxy: { '/api': { target: api, changeOrigin: false } }
	}
});
