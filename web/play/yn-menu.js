// `query_menu`: a yes-or-no question asked in a menu (C cmd.c yn_function_menu). The engine
// gives the rows; the answer is the picked row's key, the default for none or an escape.

export function asMenu(session, asked) {
  const rows = asked.kind.YesNo && JSON.parse(session.ynMenuJson?.(JSON.stringify(asked)) ?? 'null');
  if (!rows) return asked;
  return { ...asked, kind: { Menu: { items: rows, mode: 'One' } }, yn: asked.kind.YesNo.default ?? null };
}

export function ynAnswer({ yn, kind }, answer) {
  if (yn === undefined) return answer;
  const key = kind.Menu.items[answer.Menu?.[0]]?.keys[0] ?? yn;
  return key === null ? 'Cancel' : { YesNo: key };
}

// C win/tty/topl.c tty_yn_function: the choices and then the default, which the space and Enter
// give. No choices (the letter of #adjust): no [] is drawn.
export function ynLine(text, { choices, default: def }) {
  return `${text} ${choices ? `[${choices}] ` : ''}${choices && def ? `(${def}) ` : ''}`;
}

// What a key answers: null for one the question refuses. With no choices any key answers, its
// case kept; else it is lower-cased unless the choices carry a capital.
export function ynKey(key, { choices, default: def }) {
  const or = def ? { YesNo: def } : 'Cancel';
  if (key === 'Escape') {
    const leave = choices && ['q', 'n'].find((c) => choices.includes(c));
    if (!choices) return 'Cancel';
    return leave ? { YesNo: leave } : or;
  }
  if (!choices) return key.length === 1 ? { YesNo: key } : null;
  if (key === ' ' || key === 'Enter') return or;
  if (key.length !== 1) return null;
  const c = /[A-Z]/.test(choices) ? key : key.toLowerCase();
  return choices.includes(c) ? { YesNo: c } : null;
}
