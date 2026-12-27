-- w1-walls-off: the same obstacles without mention_walls say nothing
--@include mgroom
--@include m8b
des.terrain(u.ux+1, u.uy, "F"); des.terrain(u.ux, u.uy-1, " "); des.terrain(u.ux, u.uy+1, "|"); des.terrain(u.ux-1, u.uy, "T"); des.terrain(u.ux-1, u.uy-1, "-"); des.door({ x = u.ux+1, y = u.uy+1, state = "open" });at("uncursed banana", 0);
