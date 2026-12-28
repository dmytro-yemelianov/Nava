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

/* `@names` (NH_ORACLE_NAMES): the object types whose names she knows at the
   start of the log (objects[].oc_name_known) */
static void
orc_known_names(void)
{
    OSB *b = &orc_line;
    int i, c = 0;

    if (!getenv("NH_ORACLE_NAMES"))
        return;
    osb_clear(b);
    osb_put(b, "known list=[");
    for (i = 0; i < NUM_OBJECTS; i++)
        if (objects[i].oc_name_known)
            osb_f(b, "%s%d", c++ ? "," : "", i);
    osb_put(b, "]");
    orc_emit(b->p);
}

/* what she had before the log, once: her achievements (u.uachieved) and, when
   she left a level, the #overview chain (svm.mapseenchn, dungeon.c) */
static void
orc_past_level(mapseen *m)
{
    OSB *b = &orc_line;
    struct mapseen_feat *f = &m->feat;
    struct mapseen_flags *g = &m->flags;
    struct cemetery *bp;
    int i, c = 0;
    unsigned bits = g->notreachable | g->forgot << 1 | g->knownbones << 2
        | g->oracle << 3 | g->sokosolved << 4 | g->bigroom << 5
        | g->castle << 6 | g->castletune << 7 | g->valley << 8
        | g->msanctum << 9 | g->ludios << 10 | g->roguelevel << 11
        | g->quest_summons << 12 | g->questing << 13
        | g->vibrating_square << 14;

    osb_clear(b);
    osb_f(b, "seen dnum=%d dlevel=%d ureached=%d br=%d flags=%u "
             "feat=[%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d] rooms=[",
          (int) m->lev.dnum, (int) m->lev.dlevel,
          (int) svd.dungeons[m->lev.dnum].dunlev_ureached,
          m->br ? m->br->id : -1, bits, f->nfount, f->nsink, f->naltar,
          f->nthrone, f->ngrave, f->ntree, f->water, f->lava, f->ice,
          f->nshop, f->ntemple, f->msalign, f->shoptype);
    for (i = 0; i < SIZE(m->msrooms); i++)
        if (m->msrooms[i].seen || m->msrooms[i].untended)
            osb_f(b, "%s[%d,%d,%d]", c++ ? "," : "", i,
                  m->msrooms[i].seen, m->msrooms[i].untended);
    osb_put(b, "]");
    if (m->custom) {
        osb_put(b, " custom=");
        osb_str(b, m->custom);
    }
    if (m->final_resting_place) {
        osb_put(b, " dead=[");
        for (bp = m->final_resting_place; bp; bp = bp->next) {
            osb_put(b, bp == m->final_resting_place ? "[" : ",[");
            osb_str(b, bp->who);
            osb_put(b, ",");
            osb_str(b, bp->how);
            osb_f(b, ",%d]", (int) bp->bonesknown);
        }
        osb_put(b, "]");
    }
    orc_emit(b->p);
}

static void
orc_past(void)
{
    OSB *b = &orc_line;
    mapseen *m;
    int i;

    orc_known_names();
    if (u.uachieved[0]) {
        osb_clear(b);
        osb_put(b, "achieved list=[");
        for (i = 0; u.uachieved[i]; i++)
            osb_f(b, "%s%d", i ? "," : "", (int) u.uachieved[i]);
        osb_put(b, "]");
        orc_emit(b->p);
    }
    for (m = svm.mapseenchn; m; m = m->next)
        if (!on_level(&m->lev, &u.uz))
            break;
    if (m) /* she left a level: the whole chain, in its order */
        for (m = svm.mapseenchn; m; m = m->next)
            orc_past_level(m);
}
