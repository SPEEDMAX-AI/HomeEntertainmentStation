// A family ships its own stylesheet as src/css/<family>.css, and every file there
// is imported eagerly, so a family adds styles with no shared edit (API §9).
// They load after mock.css, in path order (alphabetical - a family that needs to
// win over another family's class says so to the design line).
//
// Tokens stay in the design system: a family sheet styles the family's own
// classes and reads --mock-* / speed.css tokens, it invents no colour of its own.
import.meta.glob('./css/*.css', { eager: true });
