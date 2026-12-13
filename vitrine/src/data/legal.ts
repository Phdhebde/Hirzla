/**
 * Legal fields to complete by the publisher BEFORE going live. While a value is null, the
 * pages show «À REMPLIR : …» and the deployment job refuses to publish
 * (scripts/check-dist.mjs --production).
 */
export interface LegalField { value: string | null; todo: string }

const f = (todo: string, value: string | null = null): LegalField => ({ value, todo });

export const LEGAL = {
  /** Publisher, natural person (LCEN art. 6 III-1). */
  editeurNom: f('prénom et nom de l’éditeur', 'Maxence HAEGMAN'),
  /** Postal address, or the anonymity option of LCEN art. 6 III-2 for a non-professional
   *  publisher (identity then given to the host). */
  editeurAdresse: f('adresse postale, ou mention de l’option d’anonymat de l’art. 6 III-2 LCEN si l’éditeur agit à titre non professionnel (identité alors communiquée à l’hébergeur)', 'Non publiée. L’éditeur, personne physique agissant à titre non professionnel, a choisi de préserver son anonymat (art. 6 III-2 de la LCEN) ; ses coordonnées ont été communiquées à l’hébergeur, OVH SAS.'),
  editeurTelephone: f('téléphone, si exigé (sinon écrire « Non applicable »)', 'Non publié (même motif)'),
  editeurSiren: f('SIREN, si une activité est déclarée (sinon écrire « Aucune activité déclarée »)', 'Aucune activité déclarée'),
  directeurPublication: f('prénom et nom du directeur de la publication', 'Maxence HAEGMAN'),
  responsableTraitement: f('prénom et nom du responsable du traitement', 'Maxence HAEGMAN'),
  marque: f('régime des éléments de marque (par exemple : « Le nom Hirzla, le logo et la charte graphique sont la propriété de l’éditeur, tous droits réservés. »)', 'Le nom « Hirzla », le logo et la charte graphique ne font l’objet d’aucun dépôt de marque à ce jour. Le logo et la charte sont des œuvres protégées par le droit d’auteur, dont l’éditeur est titulaire.'),
  dureeJournauxOvh: f('durée de conservation des journaux techniques d’OVHcloud (à vérifier dans le contrat d’hébergement)', 'Durée fixée par OVHcloud, hébergeur ; l’éditeur n’en conserve pas de copie'),
  signpathCommitters: f('liste des committers et reviewers, ou lien vers les membres du dépôt', 'Maxence HAEGMAN (https://github.com/Phdhebde, committer and reviewer) and m1k0t0f667 (https://github.com/m1k0t0f667, committer). Current list: https://github.com/Phdhebde/Hirzla/graphs/contributors'),
  signpathApprovers: f('approbateurs, par exemple : Max (https://github.com/Phdhebde)', 'Maxence HAEGMAN (https://github.com/Phdhebde)'),
};

export type LegalKey = keyof typeof LEGAL;
