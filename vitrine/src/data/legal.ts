/**
 * Legal fields to complete by the publisher BEFORE going live. While a value is null, the
 * pages show «À REMPLIR : …» and the deployment job refuses to publish
 * (scripts/check-dist.mjs --production).
 */
export interface LegalField { value: string | null; todo: string }

const f = (todo: string, value: string | null = null): LegalField => ({ value, todo });

export const LEGAL = {
  /** Publisher, natural person (LCEN art. 6 III-1). */
  editeurNom: f('prénom et nom de l’éditeur'),
  /** Postal address, or the anonymity option of LCEN art. 6 III-2 for a non-professional
   *  publisher (identity then given to the host). */
  editeurAdresse: f('adresse postale, ou mention de l’option d’anonymat de l’art. 6 III-2 LCEN si l’éditeur agit à titre non professionnel (identité alors communiquée à l’hébergeur)'),
  editeurTelephone: f('téléphone, si exigé (sinon écrire « Non applicable »)'),
  editeurSiren: f('SIREN, si une activité est déclarée (sinon écrire « Aucune activité déclarée »)'),
  directeurPublication: f('prénom et nom du directeur de la publication'),
  responsableTraitement: f('prénom et nom du responsable du traitement'),
  marque: f('régime des éléments de marque (par exemple : « Le nom Hirzla, le logo et la charte graphique sont la propriété de l’éditeur, tous droits réservés. »)'),
  dureeJournauxOvh: f('durée de conservation des journaux techniques d’OVHcloud (à vérifier dans le contrat d’hébergement)'),
  signpathCommitters: f('liste des committers et reviewers, ou lien vers les membres du dépôt'),
  signpathApprovers: f('approbateurs, par exemple : Max (https://github.com/Phdhebde)'),
};

export type LegalKey = keyof typeof LEGAL;
