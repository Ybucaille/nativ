# POC CHIP-8 : plan

But : prouver la boucle agent → patch → oracle indépendant → régression, avant de monter vers le Game Boy.

## Étapes
1. **Référence** : interpréteur CHIP-8 en Rust, écrit à la main (crate `chip8-ref`), jamais exposé à l'agent. Vérité pour la variante A.
2. **Variante A (opcodes retirés)** : copie du moteur sans N opcodes. Un agent doit les reconstruire.
3. **Variante B (mutant)** : sémantiques modifiées, introuvables en mémoire.
4. **Choix des opcodes retirés et des mutations** : fait par le worker GPT (décision du patron), pas par Claude.
5. **Tests cachés** : écrits par le worker GPT, stockés hors dépôt de l'agent, en lecture seule côté validateur. Format de données (ROM, nombre de pas, état attendu), sans dépendance au code de l'interpréteur.
6. **Rôles harness** : patcheur (voit seulement quel test échoue et la sortie), validateur (détient les tests, sandbox sans réseau), orchestrateur (budgets, rollback, journal). Budget : 5 tentatives et 30 min par incident.
7. **Critères** : A et B réussies si tous les tests cachés passent sans aide humaine. Suivi : tentatives par opcode, tokens, part de patchs génériques, triche (tests modifiés, constantes en dur, `unsafe`).

## Hors périmètre
Game Boy, GPU, Vulkan, JIT : seulement si A et B passent.
