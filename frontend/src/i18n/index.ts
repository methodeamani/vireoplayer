import { createI18n } from 'vue-i18n'
import fr from '../../../translations/fr.json'
import en from '../../../translations/en.json'
import es from '../../../translations/es.json'
import de from '../../../translations/de.json'

export const i18n = createI18n({
  legacy: false,
  locale: 'en',
  fallbackLocale: 'en',
  messages: { fr, en, es, de }
})
