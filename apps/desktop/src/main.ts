// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
import { mount } from 'svelte';
import App from './App.svelte';
import '@fontsource-variable/inter';
import './style.css';

mount(App, { target: document.getElementById('app')! });
