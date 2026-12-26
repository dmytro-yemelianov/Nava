/* oracle kit, O1 (M8a): the `set` items of the hero's deeds: achievements,
   oracles, tributes, the dead and born, conducts and the named fruit.
   Included by oraclestate.h; values with `_` for spaces. */
extern int oracle_keep_oracles(int);

/* `set conduct FIELD N`: a field of struct u_conduct or u_roleplay */
static int
orc_set_conduct(const char *field, long n)
{
#define ORC_C(f) { #f, &u.uconduct.f }
    static const struct {
        const char *name;
        long *at;
    } longs[] = { ORC_C(unvegetarian), ORC_C(unvegan), ORC_C(food),
                  ORC_C(gnostic), ORC_C(weaphit), ORC_C(killer),
                  ORC_C(literate), ORC_C(polypiles), ORC_C(polyselfs),
                  ORC_C(wishes), ORC_C(wisharti), ORC_C(sokocheat),
                  ORC_C(pets),
                  { "numbones", &u.uroleplay.numbones },
                  { "numrerolls", &u.uroleplay.numrerolls } };
#undef ORC_C
#define ORC_R(f) { #f, &u.uroleplay.f }
    static const struct {
        const char *name;
        boolean *at;
    } flags_[] = { ORC_R(blind), ORC_R(nudist), ORC_R(deaf), ORC_R(pauper),
                   ORC_R(reroll) };
#undef ORC_R
    int i;

    for (i = 0; i < SIZE(longs); i++)
        if (!strcmp(field, longs[i].name)) {
            *longs[i].at = n;
            return 1;
        }
    for (i = 0; i < SIZE(flags_); i++)
        if (!strcmp(field, flags_[i].name)) {
            *flags_[i].at = (n != 0);
            return 1;
        }
    return 0;
}

/* -1 for no such key, else whether it was staged */
static int
orc_set_deeds(const char *key, const char *val, const char *val2)
{
    char name[BUFSZ], opts[BUFSZ];
    int n = atoi(val2 ? val2 : val), mndx;

    Strcpy(name, val);
    orc_unscore(name);
    if (!strcmp(key, "achievement")) /* negative: a female's rank */
        record_achievement((schar) atoi(val));
    else if (!strcmp(key, "minor_oracle"))
        u.uevent.minor_oracle = (atoi(val) != 0);
    else if (!strcmp(key, "major_oracle"))
        u.uevent.major_oracle = (atoi(val) != 0);
    else if (!strcmp(key, "read_tribute"))
        u.uevent.read_tribute = (atoi(val) != 0);
    else if (!strcmp(key, "oracle_cnt"))
        return oracle_keep_oracles(atoi(val));
    else if (!strcmp(key, "died") || !strcmp(key, "born")) {
        if (!val2 || (mndx = name_to_mon(name, (int *) 0)) < LOW_PM)
            return 0;
        if (key[0] == 'd')
            svm.mvitals[mndx].died = (uchar) n;
        else
            svm.mvitals[mndx].born = (uchar) n;
    } else if (!strcmp(key, "conduct"))
        return val2 && orc_set_conduct(val, atol(val2));
    else if (!strcmp(key, "fruit")) {
        /* C's own path of the option in a game (optfn_fruit) */
        Snprintf(opts, sizeof opts, "fruit:%s", name);
        return parseoptions(opts, FALSE, FALSE);
    } else
        return -1;
    return 1;
}
