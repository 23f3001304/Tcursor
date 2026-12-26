# src/editor/controls/Controls.tsx

The one place to import the editor's controls from. Importing it also loads `controls.css`.

It passes on the controls of `fields/` (`Btn`, `Cards`, `Shelf`, `Switch`, `SwitchRow`, `TimeField`, `Picker`, `Segmented`, `NumberField`, `Slider`, `Swatches`, `ColorInput`, `Colors`) with their types and helpers, and `Item`, `Rise` and `Disclosure` from `surfaces/`.

`ResizeEdges` and `ConfirmDialog` are not settings controls and are imported directly.

### Used by

- The editor's panels and inspectors, and the HUD's pages and settings tabs.
