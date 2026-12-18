# Faiblesses du harness trouvées en route

Format : date · constat · gravité · piste.

- 2026-12-18 · `/channel_private/MEMORY.md` introuvable depuis un fil lancé sur l'appareil : les consignes de mémoire du projet ne sont pas lisibles par les fils. · moyenne · exposer la mémoire projet de façon fiable (chemin ou outil) à tous les fils.
- 2026-12-18 · Un relais du coordinateur peut contenir « ne crée rien avant go », puis un message du patron qui vaut go de façon implicite : la frontière go / pas go n'est pas explicite. · faible · carte de décision avec bouton « go » pour les actions sortantes.
- 2026-12-18 · Un worker d'un autre fournisseur (GPT) doit écrire les tests cachés du CHIP-8 mutant et les garder hors de portée de l'agent qui patche : à prouver. · à tester · premier cas d'usage du harnais multi-fournisseurs et du stockage isolé des tests.
- 2026-12-18 · Un fil ne peut pas créer de dépôt GitHub sous le bon compte (clé SSH = push seulement, gh = autre compte) : un geste humain reste nécessaire. · faible · prévoir une voie sûre de création de dépôt.
