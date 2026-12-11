import '@fontsource-variable/hanken-grotesk'
import '@fontsource-variable/martian-mono'
import { mount } from 'svelte'
import App from './App.svelte'
import './app.css'

mount(App, { target: document.getElementById('app')! })
