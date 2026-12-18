import { mount } from 'svelte';
import './app.css';
import './lib/appearance/themes.css';
import './lib/appearance/state.svelte';
import App from './App.svelte';
import { installTauriLauncher } from './lib/launcher/tauri';

installTauriLauncher();

const target = document.getElementById('app');
if (!target) throw new Error('#app introuvable');

export default mount(App, { target });
