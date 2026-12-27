-- w1-walls: mention_walls: bars, stone, wall, tree, a diagonal into a doorway
--@include mgroom
--@include m8b
des.terrain(u.ux+1, u.uy, "F"); des.terrain(u.ux, u.uy-1, " "); des.terrain(u.ux, u.uy+1, "|"); des.terrain(u.ux-1, u.uy, "T"); des.terrain(u.ux-1, u.uy-1, "-"); des.door({ x = u.ux+1, y = u.uy+1, state = "open" });
