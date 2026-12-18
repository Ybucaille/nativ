# Faiblesses du harness trouvées en route

Format : date · constat · gravité · piste.

- 2026-12-18 · `/channel_private/MEMORY.md` introuvable depuis un fil lancé sur l'appareil : les consignes de mémoire du projet ne sont pas lisibles par les fils. · moyenne · exposer la mémoire projet de façon fiable (chemin ou outil) à tous les fils.
- 2026-12-18 · Un relais du coordinateur peut contenir « ne crée rien avant go », puis un message du patron qui vaut go de façon implicite : la frontière go / pas go n'est pas explicite. · faible · carte de décision avec bouton « go » pour les actions sortantes.
- 2026-12-18 · Un worker d'un autre fournisseur (GPT) doit écrire les tests cachés du CHIP-8 mutant et les garder hors de portée de l'agent qui patche : à prouver. · à tester · premier cas d'usage du harnais multi-fournisseurs et du stockage isolé des tests.
- 2026-12-18 · Un fil ne peut pas créer de dépôt GitHub sous le bon compte (clé SSH = push seulement, gh = autre compte) : un geste humain reste nécessaire. · faible · prévoir une voie sûre de création de dépôt.
- 2026-12-18 · Compte Codex (ChatGPT Plus) ajouté par `hx account add` : le quota reste « ? » (5 h et 7 j), niveau « ok », places 1/1, alors que Codex refuse déjà (« usage limit », reset 15h13). Harness ne lit pas le quota OpenAI et placerait une tâche sur un compte épuisé. · haute · lire le quota Codex (ou détecter l'erreur « usage limit » et passer le compte en mur jusqu'au reset annoncé).
- 2026-12-18 · CORRIGÉ : le refus d'approbation venait de mon `codex exec` lancé hors harness ; le lanceur de harness fixe déjà on-request + workspace-write. Pas un défaut de harness. · aucune · —
- 2026-12-18 · CORRIGÉ : `hx run` gère déjà `cli:codex`, l'exécutant existe. Mon constat était faux (j'ai lu « Claude Code pour l'instant » dans l'aide). · aucune · aide de `hx run` à mettre à jour.
- 2026-12-18 · Le quota Codex non lu (ligne plus haut) est corrigé par la PR 77 de harness (fusion en cours) : à revérifier après le reset de 15h15 (Paris). · haute · vérifier `hx accounts` après `git pull` + `cargo build --release`.
- 2026-12-18 · Après PR 77 + relance du démon, le quota Codex reste « ? » : harness lit la connexion dans `<espace>/accounts/<id>/codex/auth.json` (CODEX_HOME par compte), pas dans `~/.codex`. Le `codex login` ordinaire du patron n'est donc pas vu, et `hx account add` n'annonce pas qu'il faut une seconde connexion. · haute · message explicite à `hx account add` (« lance CODEX_HOME=… codex login »), ou import guidé de la connexion existante.
