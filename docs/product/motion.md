# Motion System

Motion communicates state and hierarchy; it is not ambient decoration. Keep transitions short and purposeful, animate opacity and geometry together when revealing content, and avoid continuous animation when no state changes. Confirmation is brief, while attention states remain calm and do not flash. Respect reduced-motion preferences on the web and provide equivalent controls without animation.

## Tokens
| Token | Duration | Intended use |
| --- | ---: | --- |
| instant | 90 ms | immediate press/focus response |
| fast | 150 ms | small control feedback and text reveal |
| normal | 190 ms | Settings page and semantic state changes |
| slow | 280 ms | major section transition |

Easing categories: `standard` for routine property changes, `emphasized` for a deliberate state change, `enter` and `exit` for visibility, and `spring` only for restrained physical feedback. Keep spring overshoot low.

The current Settings window uses only short page/control transitions. A future Capsule may use urgency levels from 0 Silent through 4 Critical, but no capsule or event-driven urgency animation is part of this Settings task.

The desktop centralizes duration tokens. Reduce Motion changes them to 0, 60, 90, and 120 ms respectively, retaining brief state feedback while eliminating sliding and longer transitions. The sidebar selection pill moves without bounce; the theme control uses a restrained segmented indicator; page content fades briefly. The setting persists locally. The future Capsule must observe this preference when it exists. The website uses matching CSS custom properties and disables non-essential motion under `prefers-reduced-motion: reduce`.
