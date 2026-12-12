/** Shape of the glossary data of every language (src/data/glossaire/<lang>.ts). */
export interface GlossaryEntry {
  id: string;
  term: string;
  /** Synonyms, English names, standard references. */
  aka?: string[];
  definition: string;
  hirzla?: string;
  /** Related entry ids. */
  see?: string[];
}
