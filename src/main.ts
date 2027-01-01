import { mount } from 'svelte';
import './app.css';
import App from './App.svelte';

// The WebView2 runtime is the only supported browser; we still guard against a missing mount point.
const target = document.getElementById('app');
if (target) {
  mount(App, { target });
}

// Prevent the WebView from navigating away when files are dropped onto the window.
window.addEventListener('dragover', (e) => e.preventDefault());
window.addEventListener('drop', (e) => e.preventDefault());
