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
