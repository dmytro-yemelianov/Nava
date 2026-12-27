-- p1-boulder-steed: a boulder beside a wall: pushing it mounted
--@include mgroom
--@include m8b
at("boulder", 2, -1); ter("|", 3, -1); des.monster({ id = "pony", x = u.ux, y = u.uy - 1, peaceful = 1, keep_default_invent = false });
