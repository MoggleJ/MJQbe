import { mount } from 'svelte';
import './app.css';
import App from './App.svelte';
import { installTauriLauncher } from './lib/launcher/tauri';

installTauriLauncher();

const target = document.getElementById('app');
if (!target) throw new Error('#app introuvable');

export default mount(App, { target });
