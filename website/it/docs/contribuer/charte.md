---
title: Linee guida e vocabolario
description: "Linee guida di Hirzla per interfaccia e documentazione: colori esadecimali, caratteri tipografici, logo, tono, registro formale e vocabolario imposto."
---

# Linee guida e vocabolario

Questa pagina raccoglie ciò che occorre rispettare per scrivere un testo dell'interfaccia, una
pagina di documentazione o una schermata di Hirzla: colori, caratteri tipografici, logo, tono e
vocabolario. Il riferimento è la cartella [`brand/`](https://github.com/Phdhebde/Hirzla/tree/main/brand)
del repository (`README.md`, `tokens.css`, `tokens.json`). Le regole di tono e di vocabolario
riguardano i testi in francese, lingua di origine dell'applicazione e della documentazione;
le traduzioni seguono [`docs/traduction.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/traduction.md)
(in francese).

## Colori { #couleurs }

| Nome | Esadecimale | Uso |
| --- | --- | --- |
| Braise (*Brace*) | `#EF753C` | Unico colore d'accento, meno del 10 % di una superficie: logo, stati, preferiti. Mai un colore per i pulsanti. |
| Braise foncée (*Brace scura*) | `#B8501C` | Link e testo arancione su sfondo chiaro. |
| Fonte (*Ghisa*) | `#1B2023` | Sfondo scuro; testo posato sulla Braise. |
| Ardoise (*Ardesia*) | `#30373C` | Superfici scure; testo corrente su sfondo chiaro. |
| Acier (*Acciaio*) | `#5C6870` | Testo secondario su sfondo chiaro. |
| Brume (*Foschia*) | `#A9B4BA` | Testo secondario su sfondo scuro. |
| Trait (*Tratto*) | `#DDE3E6` | Bordi e separatori. |
| Givre (*Brina*) | `#F5F7F8` | Sfondo chiaro; testo su sfondo scuro. |
| Glacier (*Ghiacciaio*) | `#8FB3C2` | Riferimenti crittografici, schemi. |

Colori di stato:

| Stato | Testo | Sfondo | Forma |
| --- | --- | --- | --- |
| Scellé (*Sigillato*) | `#1F6245` | `#E3F1EA` | quadrato |
| Ouvert (*Sbloccato*) | `#8A3A12` | `#FDEBDD` | cerchio |
| Alerte (*Avviso*) | `#9B2520` | `#FBE4E2` | triangolo |

Regole:

- il testo posato sulla Braise è sempre in Fonte, mai in bianco;
- il testo arancione su sfondo chiaro è in Braise foncée, non in Braise;
- uno stato si riconosce dalla forma tanto quanto dal colore;
- la selezione e il passaggio del mouse sono in grigio neutro, mai colorati.

## Caratteri tipografici { #typographies }

Le tre famiglie sono con licenza OFL e **incorporate**: nessun caricamento da un CDN, né
nell'applicazione né in questo sito.

| Famiglia | Uso |
| --- | --- |
| Space Grotesk | Tutta l'interfaccia (titoli, testo, pulsanti), con peso 400 o 500. Il peso 600 è riservato al logotipo HIRZLA, con una spaziatura delle lettere del +6 %. |
| JetBrains Mono | Ogni valore che si ricopia: segreti, impronte, percorsi, comandi. |
| Inter | Testo lungo dei documenti e del sito. |

Niente titoli di sezione in maiuscolo spaziato: maiuscole e minuscole normali.

## Logo { #logo }

Il simbolo «gli strati»: due anelli esagonali con le aperture sfalsate intorno a un nucleo color
brace, per i due strati di cifratura, classico e post-quantistico, intorno al segreto.

| File (`brand/logo/`) | Uso |
| --- | --- |
| `hirzla-symbole-fond-sombre.svg` | Versione di riferimento, su Fonte |
| `hirzla-symbole-fond-clair.svg` | Documenti, interfacce chiare |
| `hirzla-symbole-monochrome.svg` | Un solo inchiostro, su Braise |
| `hirzla-symbole-petit-fond-clair.svg`, `hirzla-symbole-petit-fond-sombre.svg` | Sotto i 24 px: un solo anello, nucleo ingrandito (icona, favicon) |

Regole: area di rispetto pari a un quarto dell'altezza del simbolo; non ruotare gli anelli né
allinearne le aperture; né sfumature né ombre; il color brace solo al centro. In una frase si
scrive «Hirzla», non «HIRZLA».

Il nome, il logo e le linee guida non sono concessi dalla licenza del software: vedere
[Licenza](../aide/licence.md#marque).

## Interfaccia { #interface }

- Superfici piatte: lo spazio separa, un tratto sottile solo tra le colonne.
- Pulsanti a pillola; una sola azione principale per area.
- Raggi: 12 px per le schede, 20 px per le finestre di dialogo.

## Tono { #ton }

Fattuale, sobrio, diretto, con il **vous** di cortesia (in italiano, il *Lei* o una forma
impersonale).

| Si scrive | Non si scrive |
| --- | --- |
| «La cassaforte è bloccata.» (*La cassaforte è bloccata.*) | «Oups, votre coffre est fermé !» (*Ops, la vostra cassaforte è chiusa!*) |
| «Accès refusé : votre rôle ne couvre pas ce casier. Demandez l'accès à son propriétaire.» (*Accesso negato: il vostro ruolo non copre questo armadietto. Chiedete l'accesso al suo proprietario.*) | Un messaggio vago, o che fornisce un dettaglio utile a un attaccante |
| «Conçu selon les recommandations de l'ANSSI. Ni certifié ni qualifié à ce jour.» (*Progettato secondo le raccomandazioni dell'ANSSI, l'agenzia nazionale francese per la cybersicurezza. A oggi né certificato né qualificato.*) | «certifié ANSSI», «qualifié», «conforme» a uno standard di riferimento |
| Ciò che il prodotto fa realmente, con i suoi limiti | «sicurezza di livello militare», «inviolabile», «indecifrabile» |

Un messaggio di errore dice che cosa è successo e che cosa fare, senza mai citare un dato segreto.

## Vocabolario imposto { #vocabulaire-impose }

Questi termini sono fissati da [`docs/glossaire.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/glossaire.md)
(in francese): il francese nell'interfaccia e nella documentazione, l'inglese nel codice. Usate
esattamente questi nomi.

| Francese | Codice | Da evitare |
| --- | --- | --- |
| coffre (*cassaforte*) | `Vault` | base, portefeuille |
| casier (*armadietto*) | `Locker` | collection, coffre partagé |
| dossier (*cartella*) | `Folder` | répertoire, groupe |
| secret (*segreto*) | `Secret` | entrée, élément |
| scellé / descellé (*sigillato / dissigillato*) | `sealed` / `unsealed` | chiffré / déchiffré (per lo stato di un segreto) |
| verrouillé / ouvert (*bloccato / sbloccato*) | `locked` / `unlocked` | déverrouillé (per lo stato della cassaforte) |
| bail (*accesso temporaneo*) | `Lease` | accès temporaire, jeton |
| noyau (*nucleo*) | `Core` | moteur, démon, service |
| appareil (*dispositivo*) | `Device` | terminal |
| membre (*membro*) | `Member` | utilisateur (in un armadietto) |
| empreinte (*impronta*) | `Fingerprint` | hash, condensat |
| kit de recouvrement (*kit di recupero*) | `RecoveryKit` | clés de secours, codes de récupération |
| registre de transparence (*registro di trasparenza*) | `KeyLog` | annuaire des clés |
| sceau (*sigillo*) | `Seal` | coffre du serveur |
| clé d'éditeur (*chiave dell'editore*) | `PublisherKey` | certificat |

Si dice «mode Self» e «mode Serveur», con la maiuscola. Il server si scrive `hirzlad`, come
codice. Il verbo d'azione è «déverrouiller» o «ouvrir», lo stato è «ouvert». L'elenco completo,
con il significato di ogni termine, si trova nel [glossario](../aide/glossaire.md).

## In questo sito { #sur-ce-site }

Oltre a quanto precede, le pagine di questo sito seguono alcune regole formali:

- una pagina tratta un'attività o una domanda, e inizia con una frase che dice che cosa
  permette di fare;
- i libelli esatti dell'interfaccia sono in grassetto (**Nouveau secret**), i
  percorsi dei menu si scrivono «Réglages › Sécurité › Coffre»; le traduzioni citano il libello
  mostrato dall'applicazione nella loro lingua: **Nuovo segreto**, «Impostazioni › Sicurezza › Cassaforte»;
- i comandi, i percorsi e le impronte sono in `code`;
- niente lineetta lunga come punteggiatura, niente emoji decorative, nessuna immagine né
  carattere caricati da un altro sito;
- ciò che non è in una versione pubblicata è segnalato da un riquadro «Prossima versione»,
  «Non ancora disponibile» o «In sviluppo».
