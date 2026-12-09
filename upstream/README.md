# Upstream XAML reference snapshot

These files are unmodified source inputs from DynamicAero2 v1.3.0, commit
`7f80b6853299e45fd55992fab8db3c74491c10a6`. The repository URL, tag, commit,
and license are recorded in `DynamicAero2.lock`; the license text is in
`LICENSE.DynamicAero2`.

`DynamicAero2/Brushes/` contains the source brush dictionaries used to build
`../assets/themes.json`. `DynamicAero2/Styles/` contains the upstream XAML for
Aero2 controls including buttons, checkboxes, combo boxes,
context menus, expanders, focus visuals, menus, menu items, scrollbars,
sliders, status bars, tabs, text boxes, and toolbars. The snapshots are kept
for inspection and comparison; GPUI does not parse or load XAML at runtime.

Notable template details used during the visual pass:

- `Button.xaml` uses a one-pixel border and separate mouse-over, pressed,
  checked, and disabled triggers.
- `Slider.xaml` defines an 11×18 horizontal thumb and a 4-pixel track with
  5-pixel horizontal insets; hover, dragging, and disabled states change both
  thumb fill and outline.
- `Expander.xaml` uses a 19×19 circular header toggle, a path chevron, and
  distinct hover, pressed, and disabled brushes.
- `TextBox.xaml` keeps a one-pixel border and switches brushes for hover and
  disabled states.
