/** French typography: no-break spaces before double punctuation and inside guillemets. */
export function typo(text: string): string {
  return text.replace(/ ([?!;:»])/g, '\u00a0$1').replace(/« /g, '«\u00a0');
}
