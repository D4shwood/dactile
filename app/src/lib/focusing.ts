/// `{@attach takesFocus}`: a field that has the keyboard once it is there.
/// Svelte's `autofocus` leaves it with whatever had it, the play above all,
/// and what is typed for the field goes into the play.
export function takesFocus(field: HTMLElement) {
  field.focus();
}
