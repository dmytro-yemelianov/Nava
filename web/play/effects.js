// What the engine drew over the map for a moment (a ray's path), laid over its
// screen. Drawn by the effect's squares, never by its variant: an effect that
// has `squares` is drawn, so a new kind needs no change here.
// `effects_json` is [{"Kind": {"squares": [[{x, y}, {ch, kind, color, pet}], ...]}}];
// the screen's cells are [ch, kind, color, pet].
// A page that asks for less motion is given none, of the map or of the scene.
export function withEffects(rows, session) {
  if (!session.effects_json) return rows;
  session.setLessMotion?.(globalThis.window?.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false);
  const effects = JSON.parse(session.effects_json());
  if (!effects.length) return rows;
  const out = rows.map((row) => row.slice());
  for (const effect of effects) {
    for (const body of Object.values(effect)) {
      for (const [at, c] of body.squares ?? []) {
        if (out[at.y] && out[at.y][at.x]) out[at.y][at.x] = [c.ch, c.kind, c.color, c.pet];
      }
    }
  }
  return out;
}

// The squares a cursor's question takes (`cursorMarksJson`): C's symbol over each, or
// the cell with a fifth item that says it has the mark's background.
export function withMarks(rows, marks) {
  if (!marks?.squares.length) return rows;
  const out = rows.map((row) => row.slice());
  const { symbol } = marks;
  for (const { x, y } of marks.squares) {
    if (!out[y]?.[x]) continue;
    const c = out[y][x];
    out[y][x] = symbol ? [symbol.ch, symbol.kind, symbol.color, symbol.pet] : [c[0], c[1], c[2], c[3], true];
  }
  return out;
}
