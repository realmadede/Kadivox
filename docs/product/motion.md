# Motion System

Motion communicates state and hierarchy; it is not ambient decoration. Keep transitions short and purposeful, animate opacity and geometry together when revealing content, and avoid continuous animation when no state changes. Confirmation is brief, while attention states remain calm and do not flash. Respect reduced-motion preferences on the web and provide equivalent controls without animation.

## Tokens
| Token | Duration | Intended use |
| --- | ---: | --- |
| instant | 90 ms | immediate press/focus response |
| fast | 150 ms | small control feedback and text reveal |
| normal | 240 ms | state and capsule geometry changes |
| slow | 380 ms | initial entrance or major section transition |

Easing categories: `standard` for routine property changes, `emphasized` for a deliberate state change, `enter` and `exit` for visibility, and `spring` only for restrained physical feedback. Keep spring overshoot low. The current desktop prototype centralizes duration tokens; the website uses matching CSS custom properties and disables non-essential motion under `prefers-reduced-motion: reduce`.
