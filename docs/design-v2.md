# Universal Emulation Engine (UEE)

> Document de conception v2 — moteur natif from scratch — nom provisoire, architecture à challenger avec un agent de développement.

## 1. Vision

Construire une infrastructure d’émulation universelle sous Linux : l’utilisateur fournit une ROM ou un dump de jeu, le système identifie sa plateforme, sélectionne les modules nécessaires et tente de l’exécuter. L’objectif à long terme couvre **toutes les consoles**, sans restriction de génération. Le moteur doit progressivement enrichir sa compatibilité grâce à une boucle autonome d’observation, de correction et de validation, avec intervention humaine lorsque des connaissances manquent.

Linux est l’unique OS hôte visé. Cela ne signifie pas que les architectures CPU et GPU des machines Linux sont identiques. Une première cible Linux x86-64 avec Vulkan est proposée, mais non imposée par le porteur du projet.

La compatibilité totale et les performances temps réel sont des objectifs de recherche, pas des garanties. Utiliser uniquement des ROMs, dumps et firmwares obtenus légalement et autorisés pour les tests.

### Contraintes fondatrices — décision du porteur du projet

- Linux uniquement ; toutes les consoles restent dans le périmètre final.
- Développer les composants centraux en interne, from scratch : aucun assemblage de cores existants, aucun LLVM/QEMU/NIR comme moteur interne imposé, aucune couche de traduction tierce dans le chemin critique.
- Priorité à la légèreté, aux performances natives, au contrôle de la mémoire et à la maîtrise des dépendances.
- Les API système, pilotes Linux et Vulkan restent des interfaces matérielles légitimes ; réécrire les pilotes ou le noyau n’est pas demandé. Tout accès matériel plus direct devra être justifié et mesuré.
- Séparer strictement le runtime distribué du laboratoire autonome : aucune dépendance IA, aucun service distant, aucune instrumentation lourde obligatoire pendant le jeu.
- Réimplémenter ne garantit pas une accélération : mesurer et comparer avant de retenir une optimisation.

## 2. Intuition fondatrice : traduire une infinité de shaders

Unreal Engine peut générer un nombre non borné de variantes de shaders à partir de règles finies. Un compilateur peut également traiter un nombre non borné de programmes sans les connaître à l’avance. Le nombre de shaders n’est donc pas l’obstacle fondamental.

Il faut distinguer :
- compilation du code source vers une représentation ou un binaire cible ;
- traduction d’une représentation existante vers une autre ;
- décompilation ou levée de code binaire vers une représentation intermédiaire (IR) ;
- émulation des opérations ou comportements absents du matériel hôte.

Il n’est pas nécessaire d’écrire un traducteur par shader, mais chaque programme doit être traduit ou interprété lorsqu’il est rencontré, sauf réutilisation d’un résultat en cache. Un shader compilé ne permet pas toujours de retrouver son source original ; un équivalent comportemental peut suffire.

Une instruction absente du GPU hôte peut parfois être reconstruite à partir d’opérations élémentaires. Par exemple, une racine carrée peut être calculée par une méthode itérative. Attention : remplacer une multiplication-addition fusionnée par deux opérations peut modifier les arrondis. L’équivalence doit inclure la précision, les exceptions, les valeurs spéciales et les effets observables.

Des composants entiers peuvent également être simulés : tessellation, intersections de rayons, pipelines fixes. Le coût peut être prohibitif. À 60 FPS, le budget total par image est de 16,67 ms. Une émulation fonctionnelle n’est pas nécessairement jouable.

## 3. GPU virtuel universel

Ne pas chercher à fabriquer un GPU physique possédant toutes les instructions existantes et futures. Construire une abstraction logicielle capable de représenter les comportements graphiques des différentes consoles et de les abaisser vers les capacités du matériel hôte.

```mermaid
flowchart TD
 A[ROM ou dump] --> B[Identification de plateforme]
 B --> C[Frontend spécifique à la console]
 C --> D[GPU virtuel et IR commune]
 D --> E[Analyse des capacités du GPU hôte]
 E --> F[Instructions natives]
 E --> G[Lowering et émulation logicielle]
 F --> H[Optimisation et cache]
 G --> H
 H --> I[Vulkan sur Linux]
 G --> J[Fallback CPU de référence]
```

Une représentation suffisamment expressive permet de mutualiser les backends : N architectures sources et M cibles peuvent conceptuellement nécessiter N + M modules plutôt que N × M traducteurs directs. Ce bénéfice dépend de la capacité de l’IR à préserver les particularités de chaque source.

La complétude de Turing explique pourquoi un ensemble fini d’opérations peut représenter un ensemble non borné de calculs. Elle ne garantit ni l’équivalence matérielle exacte, ni le respect du timing, ni les performances. L’IR doit aussi modéliser la mémoire, les textures, les opérations atomiques, les barrières, la précision, les groupes de threads, les commandes graphiques et les effets de bord.

### Stratégie d’exécution

1. Décoder les instructions et commandes sources.
2. Lever vers une IR typée avec sémantique explicite.
3. Vérifier les capacités du GPU hôte.
4. Utiliser une opération native si son comportement est compatible.
5. Sinon, appliquer un lowering vérifié ou un fallback logiciel.
6. Optimiser, compiler et mettre en cache.
7. Comparer les résultats à une référence lorsque disponible.

Vulkan constitue le backend graphique principal proposé sous Linux ; un interpréteur CPU de référence facilite la validation. Le cache doit inclure le hash du programme, la version de l’IR, les options, les capacités et le pilote hôte. Invalider les entrées lors de changements pertinents.

## 4. Toutes les consoles : au-delà des shaders

| Exemple | Particularité graphique |
|---|---|
| Game Boy | PPU, tuiles, sprites, timing |
| PlayStation 2 | Graphics Synthesizer, unités vectorielles |
| GameCube / Wii | Flipper / Hollywood, pipeline TEV |
| PlayStation 3 | NVIDIA RSX |
| Xbox 360 | ATI Xenos |
| PlayStation 4 | AMD GCN |
| Nintendo Switch | NVIDIA Maxwell |
| PlayStation 5 | AMD RDNA 2 personnalisée |

Cette liste est illustrative, pas une limite de périmètre. Inclure également les consoles historiques, portables et futures à mesure que leurs spécifications deviennent accessibles. Certaines ne disposent d’aucun shader programmable moderne.

Le système doit également modéliser CPU, coprocesseurs, mémoire, MMU, interruptions, DMA, audio, horloges, synchronisation, stockage, périphériques, firmware et services OS. Une ROM seule ne suffit pas toujours : certains jeux nécessitent des composants système, des clés légalement disponibles, des mises à jour ou des services externes. Ne pas supposer que ces dépendances sont automatiquement récupérables.

Prévoir une architecture hybride : interprétation de référence, recompilation statique (compilation d'avance, sans génération de code pendant le jeu), recompilation dynamique (JIT) en complément pour le code automodifiant ou découvert à l'exécution, émulation bas niveau (LLE) et haut niveau (HLE) lorsque justifiée. Préserver les comportements spécifiques et les contraintes de timing au lieu de forcer tous les matériels dans un modèle GPU moderne.

### Bibliothèque de comportements matériels

Considérer chaque console comme une architecture à décrire, pas comme un émulateur à écrire. Le moteur constitue progressivement une bibliothèque de comportements matériels réutilisables (DMA, timers, tuiles et sprites, unités vectorielles, pipelines fixes…), chacun avec ses tests, ses preuves et ses sources. À l'ajout d'une plateforme, identifier les comportements déjà couverts et concentrer l'effort sur ceux qui manquent ; chaque nouvelle architecture enrichit le socle commun.

La mutualisation porte d'abord sur ces comportements et sur l'outillage (traces, incidents, oracle, boucle de correction, cache, backend Vulkan), pas sur une IR unique qui forcerait tous les matériels dans un plus petit dénominateur commun. Le compilateur génère du code spécialisé par architecture et élimine les abstractions inutiles à l'exécution.

Pour le format de description des CPU, étudier comme référence les langages de spécification formelle d'ISA, comme Sail (spécifications d'ARM et de RISC-V).

## 5. Boucle d’amélioration autonome

Le corpus de jeux devient un corpus de tests d’intégration. Les programmes de test unitaires restent indispensables. L’apprentissage est principalement matérialisé par du code, des règles de traduction, des tests et des connaissances persistantes, sans nécessité de réentraîner un modèle IA.

```mermaid
flowchart TD
 A[Corpus de ROMs et tests] --> B[Exécution instrumentée en sandbox]
 B --> C[Collecte des traces et anomalies]
 C --> D[Regroupement par cause probable]
 D --> E[Agent de résolution]
 E --> F{Connaissances suffisantes ?}
 F -->|Non| G[Demande humaine structurée]
 G --> E
 F -->|Oui| H[Patch candidat isolé]
 H --> I[Validation indépendante]
 I -->|Échec| E
 I -->|Succès| J[Tests de régression et performance]
 J -->|Succès| K[Intégration versionnée]
 J -->|Échec| E
 K --> L[Relance des jeux concernés]
 L --> B
```

Le système doit continuer les autres tâches lorsqu’un jeu est bloqué. Prioriser les anomalies qui bloquent le plus de jeux, sans sacrifier la correction. Limiter les tentatives par incident, les budgets de calcul et la durée des exécutions. Détecter les boucles stériles et escalader à un humain.

### Risque : l'illusion d'apprentissage

L'agent peut accumuler des milliers de correctifs spécifiques à un jeu sans jamais comprendre le matériel. Classer chaque correctif comme générique (niveau architecture ou comportement) ou spécifique (niveau jeu), privilégier les premiers et suivre leur proportion dans le temps : si la part de correctifs spécifiques augmente, la boucle contourne les problèmes au lieu de les résoudre.

### Exemple de demande humaine (fictif)

```yaml
incident: GPU-0042
architecture: PS3-RSX
instruction: OP_UNKNOWN_042
status: missing_semantics
blocked_games: 37
requested_information:
  - comportement des registres de destination
  - précision et arrondis
  - effets de bord et cas limites
available_evidence:
  - trace minimale reproductible
  - contexte de décodage
  - hypothèses testées et résultats
```

L’humain peut fournir une documentation, un test matériel ou une implémentation de référence. L’agent propose ensuite un correctif et relance les jeux concernés après validation.

## 6. Découverte d’instructions et synthèse de programmes

Si une machine originale ou un modèle de référence peut exécuter une instruction isolée, générer des entrées, observer les sorties et formuler des hypothèses sur sa sémantique. Par exemple, (2,3) → 6, (4,5) → 20 suggère une multiplication, sans la prouver.

Explorer les cas limites : signes, overflow, NaN, infinis, zéros signés, arrondis, masques, effets sur les flags et registres, accès mémoire, synchronisation. Les traces d’un jeu seules ne suffisent pas à identifier de façon certaine une instruction inconnue.

Utiliser synthèse de programmes, recherche de séquences équivalentes (superoptimisation), tests génératifs et, lorsque le modèle le permet, solveurs SMT ou preuves d’équivalence. L’IA propose des candidats ; le moteur déterministe exécute les shaders. Ne pas placer un LLM dans le chemin critique de rendu.

## 7. Oracle de validation

Un jeu qui démarre sans crash n’est pas nécessairement correctement émulé. Des défauts peuvent toucher les pixels, le son, les timings, la physique, les sauvegardes ou la progression après plusieurs heures.

Références possibles : matériel original instrumenté, émulateur mature (référence imparfaite), spécifications, microprogrammes de test, états CPU/GPU/mémoire, traces de commandes, captures audio et graphiques. Employer le differential testing (comparaison entre implémentations).

Prévoir des entrées reproductibles, des snapshots, des seeds fixes, des tolérances justifiées pour le rendu et des scénarios de jeu automatisés. Les captures visuelles ne suffisent pas à elles seules. En absence d’oracle fiable, marquer les correctifs comme expérimentaux, pas comme validés.

Séparer strictement l’agent qui écrit les correctifs du validateur. L’agent ne doit pas pouvoir modifier les tests de référence ou leurs seuils pour faire passer son patch. Conserver un corpus de validation indépendant et des tests de régression.

## 8. Modules proposés

| Module | Responsabilité |
|---|---|
| ROM Ingest | Identification, hash, formats, dépendances |
| Architecture Registry | Description et version des plateformes |
| Behavior Library | Comportements matériels réutilisables, avec tests et preuves |
| Universal Runtime | Exécution, ordonnanceur, temps virtuel |
| CPU Engine | Interprétation et recompilation |
| Virtual GPU | Commandes, IR, lowering, backend Vulkan |
| Device Models | Mémoire, audio, stockage, entrées, firmware |
| Execution Observer | Traces, crashs, divergences, couverture |
| Incident Scheduler | Déduplication, priorité, relance ciblée |
| AI Repair Agent | Analyse, hypothèses, patches candidats |
| Test Oracle | Comparaison indépendante |
| Regression Engine | Tests unitaires, intégration et performance |
| Knowledge Base | Sémantiques, preuves, sources, incidents |
| Human Gateway | Questions ciblées et réponses versionnées |
| Sandbox | Isolation des jeux et des patches |
| Artifact Cache | Binaires et résultats de compilation |

Isoler les ROMs, firmwares et sorties d’agents comme données non fiables. Exécuter les tests avec permissions minimales, réseau désactivé par défaut, quotas et accès restreint aux fichiers. Les patches candidats ne doivent pas accéder aux secrets, modifier l’hôte ou s’intégrer sans contrôle. Prévoir rollback, provenance et journal d’audit.

## 9. Stratégie from scratch et Linux natif

Les projets existants (Mesa/NIR, LLVM, QEMU, DXVK, VKD3D-Proton, Naga, SPIRV-Cross, émulateurs et RetroArch) servent de références documentaires, de comparaison ou d’oracles externes au laboratoire, pas de composants embarqués du moteur. Respecter les licences et la provenance des connaissances. Ne pas copier de code sans autorisation compatible.

### Composants à concevoir en interne

- Décodeurs CPU/GPU, interpréteur de référence, IR CPU/GPU propre et modèle explicite des effets mémoire et du timing.
- JIT natif : génération de code machine, allocation de registres, chaînage de blocs, invalidation du code automodifiant, gestion W^X des pages exécutables et synchronisation des caches d’instructions selon l’hôte.
- Compilateur de shaders : décodage, transformations, lowering, émission SPIR-V pour Vulkan ; le pilote reste responsable de la compilation GPU finale. Ne pas confondre SPIR-V avec le code machine du GPU.
- Gestion mémoire, ordonnanceur, modèles de périphériques, caches et sérialisation des états propres au moteur.
- Pipelines graphiques fixes et programmables : chemins spécialisés lorsque la mutualisation coûte trop cher.

### Exécution et performances

Langage : Rust (voir « Choix du langage » ci-dessous), un runtime compilé natif et des modules sélectionnés à la demande. Éviter les allocations dans les boucles critiques, les copies inutiles, les synchronisations globales et les couches d’abstraction dynamiques coûteuses. Évaluer les structures contiguës, pools, SIMD, batching et spécialisation selon les capacités de l’hôte. Prévoir des chemins rapides et un interpréteur de référence séparé ; les optimisations doivent préserver les comportements observables.

Utiliser les interfaces Linux pertinentes (mmap, gestion des threads, primitives de synchronisation, interfaces audio et entrées) sans reconstruire le système d’exploitation. Vulkan est proposé comme interface graphique native ; éviter les backends Windows et macOS. Un backend spécifique à un GPU ou DRM ne sera envisagé que si un gain mesuré justifie la perte de portabilité et le coût de maintenance.

### Choix du langage : Rust — décision du porteur du projet

Rust est retenu face à C et C++ pour quatre raisons :

- **Données non fiables.** ROMs, dumps et patchs d'agents sont traités comme hostiles (section 8). Rust élimine par construction la plupart des corruptions mémoire qu'un décodeur C ou C++ exposerait à un dump malformé.
- **Le compilateur comme premier validateur.** Dans la boucle autonome, un patch qui viole le typage ou les règles d'emprunt est rejeté avant même les tests. Ce filtre gratuit compte quand des agents écrivent la majorité du code.
- **Performances natives sans ramasse-miettes**, contrôle fin de la mémoire, `no_std` possible pour les parties critiques.
- **Outillage intégré** (cargo, tests, lints, formatage) et expérience existante du porteur (nativ64, waternoose, Aegis).

C reste l'interface d'échange (ABI C) ; C++ n'apporte rien que Rust n'offre pas ici, et ajoute la complexité et les risques mémoire.

### Points de vigilance Rust

1. **`unsafe` confiné.** JIT, pages exécutables, accès mémoire invité bruts, FFI Vulkan et appels système exigent de l'`unsafe`. Le regrouper dans quelques crates dédiées, chaque bloc commenté avec l'invariant qu'il suppose (`// SAFETY:`), couvert par des tests et vérifié sous Miri lorsque c'est possible. Interdire `unsafe` ailleurs (`#![forbid(unsafe_code)]`), et refuser tout patch d'agent qui en ajoute hors de ces crates sans validation humaine.
2. **JIT et W^X.** Une page n'est jamais inscriptible et exécutable en même temps : écrire, basculer en exécution (`mprotect`), puis synchroniser le cache d'instructions sur les hôtes qui l'exigent (ARM). Invalider proprement le code automodifiant. La recompilation statique limite cette surface.
3. **IR et graphes.** Éviter les références croisées et `Rc<RefCell<…>>` : stocker blocs, instructions et valeurs dans des tableaux contigus (arènes) adressés par des indices typés (`BlockId(u32)`…). Plus rapide, plus simple à sérialiser et à mettre en cache.
4. **Mémoire de la console invitée.** Réserver l'espace d'adressage invité avec `mmap` et y accéder par offsets plutôt que par références Rust : la mémoire invitée peut être modifiée par le DMA, les threads émulés ou le GPU, ce qui viole les hypothèses d'aliasing de Rust. Utiliser des accès explicites (lectures et écritures volatiles ou atomiques selon le cas) et gérer l'endianness de façon visible, jamais implicite.
5. **Concurrence et modèle mémoire.** Les consoles ont leurs propres règles d'ordonnancement mémoire (PowerPC, ARM faiblement ordonnés). Choisir chaque `Ordering` atomique en fonction du comportement de la machine émulée, documenter le choix, et tester avec Loom sur les primitives critiques.
6. **Arithmétique.** Les débordements paniquent en debug et bouclent en release : utiliser systématiquement `wrapping_*`, `overflowing_*` ou `checked_*` dans les sémantiques d'instructions, pour que le comportement ne dépende jamais du mode de compilation. Même rigueur pour les flottants : NaN, zéros signés, dénormalisés, FMA versus multiplication puis addition, modes d'arrondi.
7. **Modules et ABI.** Rust n'a pas d'ABI stable : ne pas charger de bibliothèques Rust dynamiques entre versions du compilateur. Sélectionner les modules à la compilation (features cargo) ou les exposer derrière une interface C, comme nativ64.
8. **Allocations dans le chemin critique.** Aucune allocation par instruction ou par image dans les boucles chaudes : pools et tampons réutilisés, préallocation au chargement. Le vérifier par mesure (compteur d'allocations en test), pas par relecture.
9. **Panics.** Une panique dans le runtime joueur ne doit pas corrompre une sauvegarde : définir la politique (`panic = "abort"` en production, sauvegardes atomiques par écriture dans un fichier temporaire puis renommage) et convertir les erreurs attendues en `Result`, jamais en `unwrap`.
10. **Toolchain et dépendances.** Rust stable uniquement, version épinglée (`rust-toolchain.toml`) ; pas de nightly, donc SIMD via `std::arch` avec détection à l'exécution plutôt que SIMD portable. Chaque crate tierce du runtime est inventoriée et justifiée (section 9), contrôlée par `cargo deny` (licences, vulnérabilités). LLVM est présent dans rustc, l'outil qui construit le moteur, pas dans le moteur : la contrainte « aucun LLVM interne » reste respectée.
11. **Temps de compilation.** Découper en un workspace de crates aux frontières stables (décodeurs, IR, backends, plateformes) dès le départ, pour que la boucle d'agents reste rapide.

### Deux produits séparés

1. Runtime joueur : binaire natif minimal, modules nécessaires uniquement, cache local, aucune IA obligatoire, fonctionnement hors ligne pour les jeux qui le permettent. Instrumentation désactivable ou compilée hors des builds de production.
2. Laboratoire : agents IA, traces détaillées, exécutions parallèles, oracles externes, synthèse de programmes, benchmarks et intégration de correctifs. Produit des versions testées du runtime ; ne modifie pas silencieusement le moteur en cours de jeu.

Les outils lourds du laboratoire peuvent être externes au runtime. Toute dépendance de production doit être inventoriée et justifiée ; les exceptions à la stratégie from scratch nécessitent une validation explicite.

## 10. Mesures de réussite

- Couverture des instructions et des comportements, par plateforme.
- Jeux détectés, démarrés, jouables et validés : catégories distinctes.
- Divergences CPU/GPU/audio, incidents uniques, régressions.
- Correctifs validés automatiquement versus interventions humaines.
- Correctifs génériques (architecture) versus spécifiques (jeu), et évolution de ce ratio.
- Part des comportements d'une nouvelle plateforme déjà couverts par la bibliothèque à son ajout.
- Temps de résolution et coût de calcul par incident.
- FPS, frametime (médiane et percentiles p95/p99), latence, coût de compilation et taux de cache.
- Taille du binaire, RSS, allocations, démarrage à froid, utilisation CPU/GPU, consommation énergétique et inventaire des dépendances de production. Comparer à des émulateurs de référence à fidélité et conditions comparables.
- Pourcentage de tests indépendants réussis, avec niveau de confiance et limites.

Ne pas confondre nombre de jeux démarrés et compatibilité complète. La progression n’est pas nécessairement monotone : les premiers correctifs peuvent débloquer de nombreux jeux, les derniers cas peuvent demander des recherches longues.

## 11. Roadmap proposée (sans réduction de la vision universelle)

1. POC : CHIP-8, instructions volontairement absentes, oracle déterministe, agent capable de proposer et valider un patch. Critère : l'agent reconstruit les instructions retirées sans intervention humaine, vérifié par des tests cachés indépendants. Si cela fonctionne, la méthode de construction d'émulateurs est démontrée. CHIP-8 est une machine virtuelle simple, pas une console matérielle moderne.
2. Game Boy : démontrer la prise en charge d’un vrai matériel, du timing, des interruptions et d’un pipeline graphique fixe.
3. Ajouter une plateforme à shaders programmables et valider la levée de code vers une IR, le lowering et le backend Vulkan.
4. Démontrer la réutilisation effective de modules entre plusieurs architectures distinctes.
5. Étendre le corpus, les scénarios automatisés, les oracles matériels et la gestion des régressions.
6. Ajouter progressivement toutes les familles de consoles, avec des niveaux de support explicites.

Le POC sert à valider la boucle d’apprentissage, pas à restreindre le produit final aux consoles anciennes. Aucun calendrier ni promesse de compatibilité universelle ne sont établis.

## 12. Mission à transmettre à l’agent de développement

Tu es chargé de challenger cette architecture et de proposer une implémentation Linux réaliste. La vision produit reste toutes les consoles ; ne la réduis pas à un simple frontend multi-émulateurs. Identifie ce qui peut réellement être mutualisé et ce qui doit rester spécifique à chaque plateforme.

Commence par :
1. Étudier les IR existantes comme références uniquement, puis spécifier notre propre IR et nos compilateurs CPU/GPU, y compris les pipelines fixes. Ne pas proposer une intégration de cores ou de compilateurs tiers comme solution par défaut.
2. Définir les interfaces entre modules, le format des descriptions d’architecture et le modèle de temps virtuel.
3. Concevoir le protocole de traces, le schéma des incidents, la base de connaissances et le Human Gateway.
4. Concevoir une boucle agent → patch → oracle indépendant → régression → intégration, avec sandbox et rollback.
5. Proposer un POC reproductible avec des instructions volontairement manquantes et des tests cachés indépendants.
6. Définir les critères de réussite, les risques, les dépendances, les licences et les limites de faisabilité.
7. Distinguer les hypothèses, les faits établis et les décisions nécessitant validation humaine.

Ne présume pas qu’un LLM peut inférer une sémantique inconnue sans preuve ni que Vulkan peut représenter fidèlement tous les matériels. Ne confonds pas apprentissage cumulatif et entraînement de modèle. Priorise les résultats vérifiables et la réutilisation de correctifs génériques plutôt que des hacks par jeu.

**Ambition finale : automatiser non seulement l’exécution des jeux, mais une partie substantielle du développement et de la maintenance des émulateurs eux-mêmes.**

## Annexe — État de l'art (décembre 2026)

Recherche web du 18 décembre 2026, sans lecture du code des projets cités. Aucun projet trouvé ne combine l'ensemble de la vision : moteur multi-consoles natif, boucle d'amélioration autonome, oracle indépendant et bibliothèque de comportements partagée. Chaque brique a en revanche des précédents.

### Agents qui construisent des émulateurs

- **EmulatorBench / Prime Agent** (Prime Intellect, Princeton, MIT, 2026) : des agents écrivent des émulateurs Sega Genesis et Game Boy Color en Rust, from scratch, sans implémentation de référence, évalués par des programmes de diagnostic écrits par des humains (flags CPU, timing PPU…). Benchmark d'agents, pas un moteur ; scores préliminaires encore faibles (0,28 au mieux dans leur tableau). Concurrent le plus direct sur la méthode, et oracle externe potentiel si le benchmark est publié. https://arxiv.org/abs/2608.23552
- **AWS Emulator** (novembre 2026) : émulateur local des services AWS, sans rapport avec les consoles, dont le code a été écrit entièrement par des agents répartis en trois équipes (écriture des tests, exécution et tickets, correctifs). Précédent industriel de la boucle de la section 5. https://www.aboutamazon.com/news/aws/how-autonomous-ai-agents-built-aws-emulator
- **Émulateur Z80 « clean room » écrit avec un LLM** : écrit à partir des spécifications, mais conçu et validé par un humain ; pas de boucle autonome. https://tinycomputers.io/posts/clean-room-z80-emulator.html

### Découverte automatique de sémantique (section 6)

- **InstrSem** (CISPA, USENIX Security 2026) : exécute une instruction dans des états variés, synthétise des fonctions mathématiques par composant modifié, puis fait muter les bits d'encodage pour retrouver les champs et généraliser. Plus de 97,81 % de RV64I retrouvé ; évalué sur RV64I, AArch64 et LA64, partiellement sur x86-64 ; découverte d'instructions non documentées et d'écarts entre QEMU et le matériel. Référence prioritaire. https://www.usenix.org/conference/usenixsecurity26/presentation/hetterich-lorenz-instrsem
- **libLISA** (mémoire de master, Radboud) : apprentissage de la sémantique d'instructions avec un minimum d'intervention humaine. https://cs.ru.nl/masters-theses/2021/J_Craaijo___libLISA:_Learning_instruction_set_architectures_from_scratch.pdf

### Génération depuis des spécifications (bibliothèque de comportements)

- **Sail** : langage de spécification formelle d'ISA qui génère émulateurs C/OCaml et définitions pour assistants de preuve ; modèle officiel RISC-V. Les émulateurs générés sont lents. https://github.com/riscv/sail-riscv
- **Pydrofoil** : compilateur multi-étapes pour spécifications Sail, plus de 230× plus rapide que l'émulateur C généré par Sail. Confirme l'intérêt d'un code spécialisé par architecture. https://www.arxiv.org/pdf/2503.04389

### Recompilation statique

- **N64Recomp** : recompile les binaires N64 en C, avec un runtime séparé (N64ModernRuntime). https://github.com/N64Recomp/N64Recomp
- **XenonRecomp** : même approche pour la Xbox 360, limitée aux hôtes x86 à cause des intrinsèques. https://hackaday.com/tag/static-recompilation
- Aucun cadre commun multi-consoles trouvé : ce sont des outils séparés par plateforme.

### Positionnement

Les travaux existants mesurent des agents (EmulatorBench), appliquent la boucle à un autre domaine (AWS Emulator) ou traitent une brique isolée (InstrSem, Sail, outils de recompilation). La différence visée par UEE : un produit qui conserve et réutilise ce qu'il apprend (bibliothèque de comportements, connaissances versionnées), avec un oracle séparé de l'agent et un runtime natif sans IA.
