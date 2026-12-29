// C win/tty/topl.c: an Escape at --More-- drops the rest of the turn's messages, but for what an
// urgent line brings back. The last line stands on the top line, unless a question is there.

export function escapeMore(state) {
  const onTop = state.mode === 'play' && state.message ? [state.message] : [];
  const rest = JSON.parse(state.session.afterEscapeJson?.(JSON.stringify([...state.messages, ...onTop])) ?? '[]');
  if (onTop.length) state.message = rest.pop() ?? '';
  state.messages = rest;
}

// A line still unread is shown behind --More-- before a question that takes the top line.
export function keepLine(state) {
  if (!state.message) return;
  state.messages = [...state.messages, `${state.message} ${state.session.moreLabel()}`];
  state.message = '';
}
