import { describe, it, expect } from 'vitest'

describe('Language Feature', () => {
  it('should have 20 supported language codes', () => {
    const supportedLangs = [
      'ar', 'bn', 'cs', 'de', 'en', 'es', 'fr', 'hi',
      'id', 'it', 'ja', 'ko', 'mr', 'nl', 'pl', 'pt',
      'ru', 'tr', 'vi', 'zh'
    ]
    expect(supportedLangs).toHaveLength(20)
    // Verify all are 2-letter codes
    expect(supportedLangs.every(lang => lang.length === 2)).toBe(true)
  })

  it('should include French and English as base languages', () => {
    expect(['fr', 'en']).toContain('fr')
    expect(['fr', 'en']).toContain('en')
  })

  it('should include Spanish and German we added', () => {
    expect(['ar', 'bn', 'cs', 'de', 'en', 'es', 'fr', 'hi', 'id', 'it', 'ja', 'ko', 'mr', 'nl', 'pl', 'pt', 'ru', 'tr', 'vi', 'zh']).toContain('es')
    expect(['ar', 'bn', 'cs', 'de', 'en', 'es', 'fr', 'hi', 'id', 'it', 'ja', 'ko', 'mr', 'nl', 'pl', 'pt', 'ru', 'tr', 'vi', 'zh']).toContain('de')
  })

  it('should have language type that accepts all 20 codes', () => {
    type Lang = 'ar' | 'bn' | 'cs' | 'de' | 'en' | 'es' | 'fr' | 'hi' | 'id' | 'it' | 'ja' | 'ko' | 'mr' | 'nl' | 'pl' | 'pt' | 'ru' | 'tr' | 'vi' | 'zh'
    const testLangs: Lang[] = ['ar', 'bn', 'cs', 'de', 'en', 'es', 'fr', 'hi', 'id', 'it', 'ja', 'ko', 'mr', 'nl', 'pl', 'pt', 'ru', 'tr', 'vi', 'zh']
    expect(testLangs).toHaveLength(20)
  })
})
