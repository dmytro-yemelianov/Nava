/* oracle kit, O1 (M8a): the imagined words. Included by oraclestate.h.
   One line for each call of a helper that drew an imagined word, while
   `log on` holds:
       word <helper> <"result">[ code=<c>] @ <caller>(<file.c>:<line>)
   The call sites of the helpers note their caller (ORC_AT, rnglog.h); each
   helper calls oracle_word with what it returns when it drew. Draws on the
   display's stream are not logged. A helper calls no other helper, so there
   is one record for one call. `bogon` is rndmonnam's buffer when a personal
   code was stripped from it, "" otherwise (NULL: not rndmonnam). */
static const char *orc_at_fn = "?", *orc_at_file = "?";
static int orc_at_line;

void
oracle_at(const char *fn, const char *file, int line)
{
    orc_at_fn = fn;
    orc_at_file = file;
    orc_at_line = line;
}

static void
orc_word_quote(FILE *f, const char *s)
{
    fputc('"', f);
    for (; *s; ++s) {
        if (*s == '"' || *s == '\\')
            fputc('\\', f);
        fputc(*s, f);
    }
    fputc('"', f);
}

const char *
oracle_word(const char *helper, const char *result, const char *bogon)
{
    const char *base = strrchr(orc_at_file, '/');
    FILE *f;

    if (!rnglog_enabled || !result)
        return result;
    f = rnglog_out();
    fprintf(f, "word %s ", helper);
    orc_word_quote(f, result);
    if (bogon)
        fprintf(f, " code=%c", *bogon ? *bogon : '-');
    fprintf(f, " @ %s(%s:%d)\n", orc_at_fn,
            base ? base + 1 : orc_at_file, orc_at_line);
    fflush(f);
    return result;
}
