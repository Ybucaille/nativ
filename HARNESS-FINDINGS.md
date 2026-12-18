# Faiblesses du harness trouvées en route

Format : date · constat · gravité · piste.

- 2026-12-18 · `/channel_private/MEMORY.md` introuvable depuis un fil lancé sur l'appareil : les consignes de mémoire du projet ne sont pas lisibles par les fils. · moyenne · exposer la mémoire projet de façon fiable (chemin ou outil) à tous les fils.
- 2026-12-18 · Un relais du coordinateur peut contenir « ne crée rien avant go », puis un message du patron qui vaut go de façon implicite : la frontière go / pas go n'est pas explicite. · faible · carte de décision avec bouton « go » pour les actions sortantes.
- 2026-12-18 · Un worker d'un autre fournisseur (GPT) doit écrire les tests cachés du CHIP-8 mutant et les garder hors de portée de l'agent qui patche : à prouver. · à tester · premier cas d'usage du harnais multi-fournisseurs et du stockage isolé des tests.
- 2026-12-18 · Un fil ne peut pas créer de dépôt GitHub sous le bon compte (clé SSH = push seulement, gh = autre compte) : un geste humain reste nécessaire. · faible · prévoir une voie sûre de création de dépôt.
- 2026-12-18 · Compte Codex (ChatGPT Plus) ajouté par `hx account add` : le quota reste « ? » (5 h et 7 j), niveau « ok », places 1/1, alors que Codex refuse déjà (« usage limit », reset 15h13). Harness ne lit pas le quota OpenAI et placerait une tâche sur un compte épuisé. · haute · lire le quota Codex (ou détecter l'erreur « usage limit » et passer le compte en mur jusqu'au reset annoncé).
- 2026-12-18 · `codex exec` ne tourne pas sans stdin fermé et refuse les demandes d'approbation (approval on-request par défaut) : un worker Codex devra être lancé avec une politique d'approbation et un bac à sable explicites. · moyenne · fixer ces options dans l'exécutant Codex de harness.
- 2026-12-18 · `hx run` ne gère que Claude Code (« pour l'instant ») : pas d'exécutant Codex. · haute · à écrire avant tout test de worker GPT.
