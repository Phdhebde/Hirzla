/** Shape of the FAQ data of every language (src/data/faq/<lang>.ts). */
export interface FaqItem {
  id: string;
  q: string;
  a: string;
  detail?: string;
  link?: { href: string; label: string };
}

export interface FaqTheme {
  id: string;
  theme: string;
  items: FaqItem[];
}
