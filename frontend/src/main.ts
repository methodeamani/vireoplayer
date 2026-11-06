import { createApp } from 'vue'
import { createPinia } from 'pinia'
import { Quasar, Dialog, Notify } from 'quasar'
import '@quasar/extras/material-icons/material-icons.css'
import 'quasar/src/css/index.sass'
import './css/app.scss'
import App from './App.vue'
import router from './router'
import { i18n } from './i18n'

const app = createApp(App)

app.use(createPinia())
app.use(router)
app.use(i18n)
app.use(Quasar, {
  plugins: { Dialog, Notify },
  config: {
    dark: true,
    brand: {
      primary: '#2dd4bf',
      secondary: '#818cf8',
      accent: '#f472b6',
      dark: '#0b1120',
      'dark-page': '#080d18',
      positive: '#34d399',
      negative: '#fb7185',
      info: '#38bdf8',
      warning: '#fbbf24'
    }
  }
})

app.mount('#app')
