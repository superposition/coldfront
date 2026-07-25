# Cold Front build plan

The first slice establishes a testable design-system spine for a male-oriented
pet story: companionship and care reframed as field craft, survival, and trust
inside the Cold Front world.

## Now — system and first contact

- Shared design tokens and atomic component library
- One atmospheric landing page
- Coatcheck component catalog
- Nuzzl-derived Playground, state matrix, scene, and token-story conventions
- Live reload for both servers
- Health endpoints and registry validation tests
- A separate Clerk development application with secrets kept out of source

## Next — define the game

- Lock the one-sentence player fantasy and the companion relationship
- Choose the primary call to action: wishlist, playtest, newsletter, or
  community
- Add real key art or game footage only after an art direction exists
- Replace provisional dispatch copy with real world/lore/product information
- Add platform and release metadata once it is confirmed

## Then — grow the website

- World/setting page
- Gameplay systems page
- Dispatch/news index and detail template
- Media kit
- Accessibility and performance budgets
- Production deployment and analytics

## Grow Coatcheck as a platform

Coatcheck lives in its own repository and crate. Cold Front is its first
consumer and reference integration. Platform work belongs in Coatcheck;
game-specific stories and styling remain here. The parity roadmap includes:

- Story discovery/registration macros
- Per-story routes and URL-controlled args/globals
- A reusable manager shell and neutral workbench CSS
- A `coatcheck dev` CLI with Topcoat hot reload
- Actions and browser interaction checks
- Accessibility checks
- Screenshot review artifacts without pixel-baseline coupling
