// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
import en from './locales/en.json';
import tr from './locales/tr.json';

export type Message = keyof typeof en;
type SameKeys = Exclude<keyof typeof en, keyof typeof tr> | Exclude<keyof typeof tr, keyof typeof en>;
const catalogsMatch: SameKeys extends never ? true : never = true;
void catalogsMatch;
export type Language = 'system' | 'en' | 'tr';
const messages: Record<Exclude<Language, 'system'>, Record<Message, string>> = { en, tr };

export function resolveLanguage(preference: Language, languages: readonly string[]) {
  if (preference !== 'system') return preference;

  for (const locale of languages) {
    const language = locale.toLowerCase().split('-')[0];
    if (language === 'en' || language === 'tr') return language;
  }
  return 'en';
}

export function translator(language: Exclude<Language, 'system'>) {
  return (message: Message, values?: Record<string, string | number>) =>
    (messages[language][message] ?? en[message]).replace(/\{(\w+)\}/g,
      (placeholder, key: string) => String(values?.[key] ?? placeholder));
}
