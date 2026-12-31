//! The Ukrainian of enlightenment, by what C writes in English.

mod predicates;
mod sentences;
mod words;

pub(super) use predicates::PREDICATES;
pub(super) use sentences::MORE_SENTENCES;
pub(super) use words::WORDS;

/// `(C's present, present, past)` of a whole line without its space and its
/// full stop; an empty past is as the present.
pub(super) const SENTENCES: &[(&str, &str, &str)] = &[
    (
        "You entered the dungeon %s ago",
        "Ви увійшли в підземелля %s тому",
        "",
    ),
    (
        "You have just started your adventure",
        "Ви щойно розпочали свою пригоду",
        "",
    ),
    (
        "It is the midnight hour",
        "Зараз опівнічна година",
        "Була опівнічна година",
    ),
    ("It is nighttime", "Зараз ніч", "Була ніч"),
    ("There is a full moon in effect", "Діють чари повні", ""),
    (
        "There is a new moon in effect",
        "Діють чари нового місяця",
        "",
    ),
    (
        "There is a full moon in effect when your adventure ended",
        "Коли ваша пригода скінчилася, діяли чари: повня",
        "",
    ),
    (
        "There is a new moon in effect when your adventure ended",
        "Коли ваша пригода скінчилася, діяли чари: новий місяць",
        "",
    ),
    (
        "You have %s, %s %s%sneeded %s level %s",
        "Ви маєте %1$s; %5$s рівня %6$s потрібно %3$s%4$s%2$s",
        "Ви мали %1$s; %5$s рівня %6$s потрібно %4$s%3$s%2$s",
    ),
    (
        "You have %s out of %s energy points (spell power)",
        "Ваша енергія (сила заклять): %s з %s",
        "",
    ),
    ("Your armor class is %s", "Ваш клас броні: %s", ""),
    (
        "Your armor class is %s, the worst possible",
        "Ваш клас броні: %s, гіршого не буває",
        "",
    ),
    (
        "Your armor class is %s, the best possible",
        "Ваш клас броні: %s, кращого не буває",
        "",
    ),
    (
        "you have %s %s stashed away in your pack",
        "у ваших речах сховано %s %s",
        "у ваших речах було сховано %s %s",
    ),
    (
        "Autopickup is off",
        "Автопідбирання вимкнено",
        "Автопідбирання було вимкнено",
    ),
    (
        "Autopickup is on, but temporarily disabled while inside the shop",
        "Автопідбирання увімкнено, але в крамниці воно не діє",
        "Автопідбирання було увімкнено, але в крамниці воно не діяло",
    ),
    (
        "Autopickup is on for all types",
        "Автопідбирання увімкнено для всього",
        "Автопідбирання було увімкнено для всього",
    ),
    (
        "Autopickup is on for '%s'",
        "Автопідбирання увімкнено для «%s»",
        "Автопідбирання було увімкнено для «%s»",
    ),
    (
        "Autopickup is on for '%s' plus thrown",
        "Автопідбирання увімкнено для «%s» і кинутого",
        "Автопідбирання було увімкнено для «%s» і кинутого",
    ),
    (
        "Autopickup is on for all types, with exceptions",
        "Автопідбирання увімкнено для всього, з винятками",
        "Автопідбирання було увімкнено для всього, з винятками",
    ),
    (
        "Autopickup is on for '%s', with exceptions",
        "Автопідбирання увімкнено для «%s», з винятками",
        "Автопідбирання було увімкнено для «%s», з винятками",
    ),
    (
        "Autopickup is on for '%s' plus thrown, with exceptions",
        "Автопідбирання увімкнено для «%s» і кинутого, з винятками",
        "Автопідбирання було увімкнено для «%s» і кинутого, з винятками",
    ),
    ("Your strength is %s", "Сила: %s", ""),
    ("Your dexterity is %s", "Спритність: %s", ""),
    ("Your constitution is %s", "Статура: %s", ""),
    ("Your intelligence is %s", "Інтелект: %s", ""),
    ("Your wisdom is %s", "Мудрість: %s", ""),
    ("Your charisma is %s", "Харизма: %s", ""),
    (
        "Total elapsed playing time is%s",
        "Час, проведений у грі:%s",
        "",
    ),
    (
        "You fumble",
        "Усе падає у вас із рук",
        "Усе падало у вас із рук",
    ),
    (
        "You fall asleep uncontrollably",
        "Ви раз у раз засинаєте",
        "Ви раз у раз засинали",
    ),
    (
        "You hunger rapidly",
        "Ви швидко голоднієте",
        "Ви швидко голодніли",
    ),
    (
        "You do not wear any armor",
        "Ви не носите обладунку",
        "Ви не носили обладунку",
    ),
    (
        "You are swallowed by %s and are being digested%s",
        "Вас проковтнули й перетравлюють: %s%s",
        "",
    ),
    (
        "You are swallowed by %s and were being digested%s",
        "Вас проковтнули й перетравлювали: %s%s",
        "",
    ),
    (
        "You are swallowed by %s and got totally digested%s",
        "Вас проковтнули й перетравили: %s%s",
        "",
    ),
    ("You are engulfed by %s%s", "Вас поглинуло: %s%s", ""),
    (
        "You are held by %s (%s)",
        "Вас тримає %s (%s)",
        "Вас тримав %s (%s)",
    ),
    (
        "You are holding %s (%s)",
        "Ви тримаєте: %s (%s)",
        "Ви тримали: %s (%s)",
    ),
    (
        "%s is trapped in %s%s",
        "%s — у пастці: %s%s",
        "%s був у пастці: %s%s",
    ),
    ("%s is trapped%s", "%s — у пастці%s", "%s був у пастці%s"),
    (
        "%s is stuck in %s%s",
        "%s не може вирватися: %s%s",
        "%s не міг вирватися: %s%s",
    ),
    ("%s is sinking into %s%s", "%s тоне: %s%s", "%s тонув: %s%s"),
    (
        "%s has wounded %s",
        "%s має поранені %s",
        "%s мав поранені %s",
    ),
    (
        "%s has a wounded left %s",
        "%s має поранену ліву %s",
        "%s мав поранену ліву %s",
    ),
    (
        "%s has a wounded right %s",
        "%s має поранену праву %s",
        "%s мав поранену праву %s",
    ),
    ("You have %s skill with %s", "Ваша навичка «%2$s»: %1$s", ""),
    (
        "You have %s skill with %s and can enhance that",
        "Ваша навичка «%2$s»: %1$s, і ви можете її поліпшити",
        "",
    ),
    (
        "You have %s skill with %s and could have enhanced that",
        "Ваша навичка «%2$s»: %1$s, і ви могли її поліпшити",
        "",
    ),
    (
        "You have %s skill with %s and two weapons",
        "Ваша навичка «%2$s»: %1$s, так само як бій двома зброями",
        "",
    ),
    (
        "You also have %s skill with %s and two weapons",
        "Також ваша навичка «%2$s»: %1$s, так само як бій двома зброями",
        "",
    ),
    ("You are %s in %s", "Ваша навичка «%2$s»: %1$s", ""),
    (
        "You are %s in %s and can enhance that",
        "Ваша навичка «%2$s»: %1$s, і ви можете її поліпшити",
        "",
    ),
    (
        "You are %s in %s and could have enhanced that",
        "Ваша навичка «%2$s»: %1$s, і ви могли її поліпшити",
        "",
    ),
    (
        "You are %s in %s and two weapons",
        "Ваша навичка «%2$s»: %1$s, так само як бій двома зброями",
        "",
    ),
    (
        "You also are %s in %s and two weapons",
        "Також ваша навичка «%2$s»: %1$s, так само як бій двома зброями",
        "",
    ),
    (
        "Your skill in %s is limited by being %s with two weapons",
        "Вашу навичку «%s» обмежує рівень бою двома зброями: %s",
        "Вашу навичку «%s» обмежував рівень бою двома зброями: %s",
    ),
    (
        "Your two weapon skill is limited by being %s with %s",
        "Ваш бій двома зброями обмежує рівень навички «%2$s»: %1$s",
        "Ваш бій двома зброями обмежував рівень навички «%2$s»: %1$s",
    ),
    (
        "Your two weapon skill is limited by having no skill with %s",
        "Ваш бій двома зброями обмежує брак навички «%s»",
        "Ваш бій двома зброями обмежував брак навички «%s»",
    ),
    (
        "Your skill in %s is also limited by being %s with two weapons",
        "Вашу навичку «%s» також обмежує рівень бою двома зброями: %s",
        "Вашу навичку «%s» також обмежував рівень бою двома зброями: %s",
    ),
    (
        "Your two weapon skill is also limited by being %s with %s",
        "Ваш бій двома зброями також обмежує рівень навички «%2$s»: %1$s",
        "Ваш бій двома зброями також обмежував рівень навички «%2$s»: %1$s",
    ),
    (
        "Your two weapon skill is also limited by having no skill with %s",
        "Ваш бій двома зброями також обмежує брак навички «%s»",
        "Ваш бій двома зброями також обмежував брак навички «%s»",
    ),
    (
        "You can enhance skill with %s",
        "Ви можете поліпшити навичку «%s»",
        "Ви могли поліпшити навичку «%s»",
    ),
    (
        "You can enhance skills with %s and also with %s",
        "Ви можете поліпшити навички «%s», а також «%s»",
        "Ви могли поліпшити навички «%s», а також «%s»",
    ),
    (
        "You can enhance skills with %s, %s, and %s",
        "Ви можете поліпшити навички «%s», «%s» і «%s»",
        "Ви могли поліпшити навички «%s», «%s» і «%s»",
    ),
    ("Your alignment is %s", "Рахунок вашого світогляду: %s", ""),
    (
        "Your items are protected from fire",
        "Ваші речі захищені від вогню",
        "Ваші речі були захищені від вогню",
    ),
    (
        "Your items are protected from cold",
        "Ваші речі захищені від холоду",
        "Ваші речі були захищені від холоду",
    ),
    (
        "Your items are protected from disintegration",
        "Ваші речі захищені від розпаду",
        "Ваші речі були захищені від розпаду",
    ),
    (
        "Your items are protected from electric shocks",
        "Ваші речі захищені від ударів струму",
        "Ваші речі були захищені від ударів струму",
    ),
    (
        "Your items are protected from acid",
        "Ваші речі захищені від кислоти",
        "Ваші речі були захищені від кислоти",
    ),
    (
        "Your items are somewhat protected from fire",
        "Ваші речі дещо захищені від вогню",
        "Ваші речі були дещо захищені від вогню",
    ),
    (
        "Your items are somewhat protected from cold",
        "Ваші речі дещо захищені від холоду",
        "Ваші речі були дещо захищені від холоду",
    ),
    (
        "Your items are somewhat protected from disintegration",
        "Ваші речі дещо захищені від розпаду",
        "Ваші речі були дещо захищені від розпаду",
    ),
    (
        "Your items are somewhat protected from electric shocks",
        "Ваші речі дещо захищені від ударів струму",
        "Ваші речі були дещо захищені від ударів струму",
    ),
    (
        "Your items are somewhat protected from acid",
        "Ваші речі дещо захищені від кислоти",
        "Ваші речі були дещо захищені від кислоти",
    ),
    (
        "You resist hallucinations",
        "Ви не піддаєтеся галюцинаціям",
        "Ви не піддавалися галюцинаціям",
    ),
    (
        "You see invisible",
        "Ви бачите невидиме",
        "Ви бачили невидиме",
    ),
    (
        "You will see invisible when not blind",
        "Ви бачитимете невидиме, коли прозрієте",
        "Ви бачили б невидиме, якби прозріли",
    ),
    (
        "You would see invisible if not blind",
        "Ви бачили б невидиме, якби не були сліпі",
        "",
    ),
    (
        "You could be clairvoyant",
        "Ви могли б бути ясновидцем",
        "Ви могли б бути ясновидцем",
    ),
    (
        "You will confuse monsters when hitting them%s",
        "Ваші удари збиватимуть чудовиськ з пантелику%s",
        "Ваші удари збивали б чудовиськ з пантелику%s",
    ),
    ("You would be stealthy", "Ви рухалися б нечутно", ""),
    (
        "You would be stealthy if not mounted",
        "Ви рухалися б нечутно, якби не їхали верхи",
        "",
    ),
    (
        "You aggravate monsters",
        "Ви дратуєте чудовиськ",
        "Ви дратували чудовиськ",
    ),
    ("You cause conflict", "Ви сієте розбрат", "Ви сіяли розбрат"),
    ("You would levitate", "Ви левітували б", ""),
    (
        "You would levitate if not trapped",
        "Ви левітували б, якби не були в пастці",
        "",
    ),
    (
        "You would levitate if surroundings permitted",
        "Ви левітували б, якби дозволяло оточення",
        "",
    ),
    (
        "You would levitate if not trapped and if surroundings permitted",
        "Ви левітували б, якби не були в пастці й дозволяло оточення",
        "",
    ),
    (
        "You would fly if you weren't levitating",
        "Ви літали б, якби не левітували",
        "",
    ),
    (
        "You would fly if you weren't trapped",
        "Ви літали б, якби не були в пастці",
        "",
    ),
    (
        "You would fly if surroundings permitted",
        "Ви літали б, якби дозволяло оточення",
        "",
    ),
    (
        "You would fly if circumstances permitted",
        "Ви літали б, якби дозволяли обставини",
        "",
    ),
    (
        "You could cling to the ceiling if you weren't underwater",
        "Ви могли б триматися на стелі, якби не були під водою",
        "",
    ),
    (
        "You could cling to the ceiling if there was one",
        "Ви могли б триматися на стелі, якби вона була",
        "",
    ),
    (
        "You could cling to the ceiling if there was one and you weren't underwater",
        "Ви могли б триматися на стелі, якби вона була, а ви не були під водою",
        "",
    ),
    (
        "You regenerate",
        "Ваші рани швидко гояться",
        "Ваші рани швидко гоїлися",
    ),
    (
        "You take half physical damage",
        "Ви зазнаєте половини фізичної шкоди",
        "Ви зазнавали половини фізичної шкоди",
    ),
    (
        "You take half spell damage",
        "Ви зазнаєте половини шкоди від чарів",
        "Ви зазнавали половини шкоди від чарів",
    ),
    (
        "You take reduced physical damage",
        "Ви зазнаєте меншої фізичної шкоди",
        "Ви зазнавали меншої фізичної шкоди",
    ),
    (
        "You take reduced spell damage",
        "Ви зазнаєте меншої шкоди від чарів",
        "Ви зазнавали меншої шкоди від чарів",
    ),
    (
        "You take reduced poison gas damage",
        "Ви зазнаєте меншої шкоди від отруйного газу",
        "Ви зазнавали меншої шкоди від отруйного газу",
    ),
    (
        "Your spell casting is impaired by metallic armor",
        "Вашим закляттям заважає металевий обладунок",
        "Вашим закляттям заважав металевий обладунок",
    ),
    (
        "Your spell casting is impaired by metallic armor, mitigated by your robe",
        "Вашим закляттям заважає металевий обладунок, а ряса це пом'якшує",
        "Вашим закляттям заважав металевий обладунок, а ряса це пом'якшувала",
    ),
    (
        "Your spell casting is enhanced by wearing a robe",
        "Вашим закляттям допомагає ряса",
        "Вашим закляттям допомагала ряса",
    ),
    (
        "You would polymorph periodically if not locked into your current form",
        "Ви перетворювалися б час від часу, якби ваша теперішня подоба не була незмінною",
        "",
    ),
    (
        "You would change shape periodically if not locked into your current form",
        "Ви змінювали б подобу час від часу, якби ваша теперішня подоба не була незмінною",
        "",
    ),
    (
        "You can not change from your current form",
        "Ви не можете змінити свою подобу",
        "Ви не могли змінити свою подобу",
    ),
];
