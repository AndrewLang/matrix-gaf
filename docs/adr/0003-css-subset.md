# ADR-0003: Incremental CSS support

- Status: Accepted
- Date: 2026-12-19
- Decision owners: Matrix-GAF maintainers

## Context

The planned style system uses CSS-like syntax but must map to typed control
properties, behave consistently across desktop and browser targets, and provide
actionable diagnostics for unsupported constructs.

## Decision

Do not implement or select a CSS engine in M0. When `gaf-style` begins, publish
a tested support matrix and start with the subset in the implementation
specification: basic type/class/id and descendant selectors, interaction
pseudo-states, variables, colors, spacing, typography, borders, flex/grid, and
sizing. Unsupported declarations must be diagnosed rather than silently
ignored.

## Consequences

The initial crate split and contracts remain independent of a parser choice.
Tailwind output and advanced CSS features require fixtures and explicit
compatibility decisions.

## Validation

Before M4, compare candidate parsers against real generated CSS fixtures and
record supported syntax, diagnostics, and theme-reload behavior.
