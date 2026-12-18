# Faiblesses du harness trouvées en route

Format : date · constat · gravité · piste.

- 2026-12-18 · `/channel_private/MEMORY.md` introuvable depuis un fil lancé sur l'appareil : les consignes de mémoire du projet ne sont pas lisibles par les fils. · moyenne · exposer la mémoire projet de façon fiable (chemin ou outil) à tous les fils.
- 2026-12-18 · Un relais du coordinateur peut contenir « ne crée rien avant go », puis un message du patron qui vaut go de façon implicite : la frontière go / pas go n'est pas explicite. · faible · carte de décision avec bouton « go » pour les actions sortantes.
