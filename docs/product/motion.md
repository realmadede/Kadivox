# Motion System

Motion communicates state and hierarchy; it is not ambient decoration. Keep transitions short and purposeful, animate opacity and geometry together when revealing content, and avoid continuous animation when no state changes. Confirmation is brief, while attention states remain calm and do not flash. Respect reduced-motion preferences on the web and provide equivalent controls without animation.

## Tokens
| Token | Duration | Intended use |
| --- | ---: | --- |
| instant | 90 ms | immediate press/focus response |
| fast | 150 ms | small control feedback and text reveal |
| normal | 240 ms | state and capsule geometry changes |
| slow | 380 ms | initial entrance or major section transition |

Easing categories: `standard` for routine property changes, `emphasized` for a deliberate state change, `enter` and `exit` for visibility, and `spring` only for restrained physical feedback. Keep spring overshoot low.

Capsule urgency uses five levels: 0 Silent, 1 subtle state change, 2 compact expansion, 3 persistent attention state, and 4 critical error. In the current prototype, waiting and error remain visible with restrained amber/red accents; success is a short-height confirmation state. Nothing flashes or runs a continuous animation loop. Settings suppresses the capsule while it is open.

The desktop prototype centralizes duration tokens and collapses them to 1 ms under its Reduce motion control. The website uses matching CSS custom properties and disables non-essential motion under `prefers-reduced-motion: reduce`.
